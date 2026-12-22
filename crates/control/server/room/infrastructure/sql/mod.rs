//! Limits on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, DbErr, EntityTrait, QueryFilter, QueryOrder, SqlErr,
    TransactionTrait,
};
use voltrs::{Error, Result};

use self::entity::{limit, member};
use crate::app::ResultExt;
use crate::room::domain::{Limit, LimitRepository};

const SAVE: &str = "cannot save the limit";

/// The room module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateLibraries), Box::new(migration::DropRoomMachine)]
}

pub struct SqlLimits {
    db: DatabaseConnection,
}

impl SqlLimits {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<limit::Model> for Limit {
    fn from(row: limit::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            max_running: u32::try_from(row.max_running).unwrap_or(1).max(1),
            open_swap: row.open_swap,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

fn taken(error: DbErr) -> Error {
    match error.sql_err() {
        Some(SqlErr::UniqueConstraintViolation(_)) => {
            Error::conflict("One of these servers has just joined another limit.")
        }
        _ => Err::<(), _>(error).or_internal(SAVE).unwrap_err(),
    }
}

#[async_trait]
impl LimitRepository for SqlLimits {
    async fn save(&self, stored: &Limit, servers: &[String]) -> Result<()> {
        let row = limit::ActiveModel {
            id: Set(stored.id.clone()),
            owner_id: Set(stored.owner_id.clone()),
            name: Set(stored.name.clone()),
            max_running: Set(i32::try_from(stored.max_running).unwrap_or(i32::MAX)),
            open_swap: Set(stored.open_swap),
            created_at: Set(stored.created_at),
            updated_at: Set(stored.updated_at),
        };
        let columns =
            [limit::Column::Name, limit::Column::MaxRunning, limit::Column::OpenSwap, limit::Column::UpdatedAt];
        let transaction = self.db.begin().await.or_internal(SAVE)?;
        limit::Entity::insert(row)
            .on_conflict(OnConflict::column(limit::Column::Id).update_columns(columns).to_owned())
            .exec_without_returning(&transaction)
            .await
            .or_internal(SAVE)?;
        member::Entity::delete_many()
            .filter(member::Column::LibraryId.eq(stored.id.as_str()))
            .exec(&transaction)
            .await
            .or_internal(SAVE)?;
        if !servers.is_empty() {
            let rows = servers.iter().map(|server_id| member::ActiveModel {
                server_id: Set(server_id.clone()),
                library_id: Set(stored.id.clone()),
            });
            // The key is the server: a row left after the delete belongs to another limit.
            member::Entity::insert_many(rows).exec_without_returning(&transaction).await.map_err(taken)?;
        }
        transaction.commit().await.or_internal(SAVE)
    }

    async fn get(&self, id: &str) -> Result<Option<Limit>> {
        let row = limit::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the limit")?;
        Ok(row.map(Limit::from))
    }

    async fn owned_by(&self, owners: &[String]) -> Result<Vec<Limit>> {
        let rows = limit::Entity::find()
            .filter(limit::Column::OwnerId.is_in(owners.iter().cloned()))
            .order_by_asc(limit::Column::Name)
            .order_by_asc(limit::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list limits")?;
        Ok(rows.into_iter().map(Limit::from).collect())
    }

    async fn of_server(&self, server_id: &str) -> Result<Option<Limit>> {
        let row = member::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot load the limit")?;
        match row {
            Some(row) => self.get(&row.library_id).await,
            None => Ok(None),
        }
    }

    async fn servers(&self, id: &str) -> Result<Vec<String>> {
        let rows = member::Entity::find()
            .filter(member::Column::LibraryId.eq(id))
            .order_by_asc(member::Column::ServerId)
            .all(&self.db)
            .await
            .or_internal("cannot list the limit's servers")?;
        Ok(rows.into_iter().map(|row| row.server_id).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        let transaction = self.db.begin().await.or_internal("cannot delete the limit")?;
        member::Entity::delete_many()
            .filter(member::Column::LibraryId.eq(id))
            .exec(&transaction)
            .await
            .or_internal("cannot delete the limit")?;
        limit::Entity::delete_by_id(id).exec(&transaction).await.or_internal("cannot delete the limit")?;
        transaction.commit().await.or_internal("cannot delete the limit")
    }

    async fn forget_server(&self, server_id: &str) -> Result<()> {
        member::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot update the limit")?;
        Ok(())
    }
}
