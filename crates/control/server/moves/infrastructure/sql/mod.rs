//! Homes and copies on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, ExprTrait, OnConflict};
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, TransactionTrait};
use voltrs::Result;

use self::entity::{copy, home};
use crate::app::ResultExt;
use crate::moves::domain::{CopyKind, HomeRecord, HomeRepository, ServerCopy};

const SAVE: &str = "cannot save where the server is";
const LOAD: &str = "cannot load where the server is";

/// The moves module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateMoves)]
}

pub struct SqlHomes {
    db: DatabaseConnection,
}

impl SqlHomes {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Changes `column` of the server's row, which is created first when there is none.
    async fn set(&self, server_id: &str, values: &[(home::Column, Expr)]) -> Result<()> {
        home::Entity::insert(row(&HomeRecord::new(server_id)))
            .on_conflict(OnConflict::column(home::Column::ServerId).do_nothing().to_owned())
            .exec_without_returning(&self.db)
            .await
            .or_internal(SAVE)?;
        let mut update = home::Entity::update_many().filter(home::Column::ServerId.eq(server_id));
        for (column, value) in values {
            update = update.col_expr(*column, value.clone());
        }
        update.exec(&self.db).await.or_internal(SAVE)?;
        Ok(())
    }
}

fn row(home: &HomeRecord) -> home::ActiveModel {
    home::ActiveModel {
        server_id: Set(home.server_id.clone()),
        epoch: Set(i64::try_from(home.epoch).unwrap_or(i64::MAX)),
        origin_machine_id: Set(home.origin.clone()),
        changed_at: Set(home.changed_at),
        resumed_at: Set(home.resumed_at),
        resume_alone: Set(home.resume_alone),
        copy_minutes: Set(i32::try_from(home.copy_minutes).unwrap_or(i32::MAX)),
    }
}

impl From<home::Model> for HomeRecord {
    fn from(row: home::Model) -> Self {
        Self {
            server_id: row.server_id,
            epoch: u64::try_from(row.epoch).unwrap_or_default(),
            origin: row.origin_machine_id,
            changed_at: row.changed_at,
            resumed_at: row.resumed_at,
            resume_alone: row.resume_alone,
            copy_minutes: u32::try_from(row.copy_minutes).unwrap_or_default(),
        }
    }
}

impl From<copy::Model> for ServerCopy {
    fn from(row: copy::Model) -> Self {
        Self {
            server_id: row.server_id,
            machine_id: row.machine_id,
            kind: CopyKind::parse(&row.kind),
            taken_at: row.taken_at,
            bytes: u64::try_from(row.bytes).unwrap_or_default(),
            at_rest: row.at_rest,
        }
    }
}

#[async_trait]
impl HomeRepository for SqlHomes {
    async fn get(&self, server_id: &str) -> Result<HomeRecord> {
        let row = home::Entity::find_by_id(server_id).one(&self.db).await.or_internal(LOAD)?;
        Ok(row.map_or_else(|| HomeRecord::new(server_id), HomeRecord::from))
    }

    async fn next_epoch(&self, server_id: &str) -> Result<u64> {
        self.set(server_id, &[(home::Column::Epoch, Expr::col(home::Column::Epoch).add(1))]).await?;
        Ok(self.get(server_id).await?.epoch)
    }

    async fn set_origin(&self, server_id: &str, origin: Option<&str>) -> Result<()> {
        self.set(server_id, &[(home::Column::OriginMachineId, Expr::value(origin.map(str::to_owned)))]).await
    }

    async fn set_changed(&self, server_id: &str, at: i64) -> Result<()> {
        self.set(server_id, &[(home::Column::ChangedAt, Expr::value(at))]).await
    }

    async fn set_resumed(&self, server_id: &str, at: i64) -> Result<()> {
        self.set(server_id, &[(home::Column::ResumedAt, Expr::value(at))]).await
    }

    async fn set_preferences(&self, server_id: &str, resume_alone: bool, copy_minutes: u32) -> Result<()> {
        let minutes = i32::try_from(copy_minutes).unwrap_or(i32::MAX);
        let values =
            [(home::Column::ResumeAlone, Expr::value(resume_alone)), (home::Column::CopyMinutes, Expr::value(minutes))];
        self.set(server_id, &values).await
    }

    async fn leaving(&self, machine_id: &str) -> Result<Vec<HomeRecord>> {
        let filter = home::Column::OriginMachineId.eq(machine_id);
        let rows = home::Entity::find().filter(filter).all(&self.db).await.or_internal(LOAD)?;
        Ok(rows.into_iter().map(HomeRecord::from).collect())
    }

    async fn copies(&self, server_id: &str) -> Result<Vec<ServerCopy>> {
        let filter = copy::Column::ServerId.eq(server_id);
        let rows = copy::Entity::find().filter(filter).all(&self.db).await.or_internal(LOAD)?;
        Ok(rows.into_iter().map(ServerCopy::from).collect())
    }

    async fn copies_on(&self, machine_id: &str) -> Result<Vec<ServerCopy>> {
        let filter = copy::Column::MachineId.eq(machine_id);
        let rows = copy::Entity::find().filter(filter).all(&self.db).await.or_internal(LOAD)?;
        Ok(rows.into_iter().map(ServerCopy::from).collect())
    }

    async fn keep(&self, kept: &ServerCopy) -> Result<()> {
        let mut replaced = vec![kept.kind.as_str()];
        if kept.kind == CopyKind::Spare {
            replaced.push(CopyKind::Leaving.as_str());
        }
        let transaction = self.db.begin().await.or_internal(SAVE)?;
        copy::Entity::delete_many()
            .filter(copy::Column::ServerId.eq(kept.server_id.as_str()))
            .filter(copy::Column::MachineId.eq(kept.machine_id.as_str()))
            .filter(copy::Column::Kind.is_in(replaced))
            .exec(&transaction)
            .await
            .or_internal(SAVE)?;
        let row = copy::ActiveModel {
            server_id: Set(kept.server_id.clone()),
            machine_id: Set(kept.machine_id.clone()),
            kind: Set(kept.kind.as_str().to_owned()),
            taken_at: Set(kept.taken_at),
            bytes: Set(i64::try_from(kept.bytes).unwrap_or(i64::MAX)),
            at_rest: Set(kept.at_rest),
        };
        copy::Entity::insert(row).exec_without_returning(&transaction).await.or_internal(SAVE)?;
        transaction.commit().await.or_internal(SAVE)
    }

    async fn drop_copy(&self, server_id: &str, machine_id: &str, kind: CopyKind) -> Result<()> {
        let key = (server_id.to_owned(), machine_id.to_owned(), kind.as_str().to_owned());
        copy::Entity::delete_by_id(key).exec(&self.db).await.or_internal(SAVE)?;
        Ok(())
    }

    async fn forget_server(&self, server_id: &str) -> Result<()> {
        let copies = copy::Entity::delete_many().filter(copy::Column::ServerId.eq(server_id));
        copies.exec(&self.db).await.or_internal(SAVE)?;
        home::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal(SAVE)?;
        Ok(())
    }
}
