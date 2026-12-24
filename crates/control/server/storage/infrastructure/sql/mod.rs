//! Storage targets and backup settings on SQLite, PostgreSQL and MySQL.

mod check;
mod entity;
mod migration;
mod usage;

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};
use voltrs::Result;

use entity::{policy, target};

pub use check::SqlChecks;
pub use usage::SqlUsage;

use crate::app::ResultExt;
use crate::storage::domain::{
    BackupPolicy, PolicyRepository, StorageKind, StorageTarget, TargetRepository, TargetSettings,
};

/// The storage module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateStorage),
        Box::new(migration::CreateUsage),
        Box::new(migration::AddSaved),
        Box::new(migration::CreateChecks),
    ]
}

pub struct SqlTargets {
    db: DatabaseConnection,
}

impl SqlTargets {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<target::Model> for StorageTarget {
    fn from(row: target::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            // Only known kinds are ever stored.
            kind: StorageKind::parse(&row.kind).unwrap_or(StorageKind::Local),
            settings: serde_json::from_str::<TargetSettings>(&row.settings).unwrap_or_default(),
            sealed_secret: row.sealed_secret,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl TargetRepository for SqlTargets {
    async fn insert(&self, value: &StorageTarget) -> Result<()> {
        let row = target::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            name: Set(value.name.clone()),
            kind: Set(value.kind.as_str().to_owned()),
            settings: Set(serde_json::to_string(&value.settings).or_internal("cannot encode the storage")?),
            sealed_secret: Set(value.sealed_secret.clone()),
            created_at: Set(value.created_at),
        };
        target::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the storage")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<StorageTarget>> {
        let row = target::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the storage")?;
        Ok(row.map(StorageTarget::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<StorageTarget>> {
        let rows = target::Entity::find()
            .filter(target::Column::OwnerId.eq(owner_id))
            .order_by_asc(target::Column::Name)
            .order_by_asc(target::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list storage")?;
        Ok(rows.into_iter().map(StorageTarget::from).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        target::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the storage")?;
        Ok(())
    }

    async fn set_secret(&self, id: &str, sealed_secret: &str) -> Result<()> {
        let row = target::ActiveModel {
            id: Set(id.to_owned()),
            sealed_secret: Set(Some(sealed_secret.to_owned())),
            ..Default::default()
        };
        target::Entity::update(row).exec(&self.db).await.or_internal("cannot update the storage")?;
        Ok(())
    }
}

pub struct SqlPolicies {
    db: DatabaseConnection,
}

impl SqlPolicies {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl PolicyRepository for SqlPolicies {
    async fn get(&self, server_id: &str) -> Result<Option<BackupPolicy>> {
        let row = policy::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot load backups")?;
        Ok(row.map(BackupPolicy::from))
    }

    async fn save(&self, value: &BackupPolicy) -> Result<()> {
        let row = policy::ActiveModel {
            server_id: Set(value.server_id.clone()),
            target_id: Set(value.target_id.clone()),
            keep_snapshots: Set(i32::try_from(value.keep_snapshots).unwrap_or(i32::MAX)),
            after_stop: Set(value.after_stop),
            sealed_password: Set(value.sealed_password.clone()),
            updated_at: Set(value.updated_at),
            saved: Set(false),
        };
        // `saved` belongs to `set_saved` alone.
        let columns = [
            policy::Column::TargetId,
            policy::Column::KeepSnapshots,
            policy::Column::AfterStop,
            policy::Column::SealedPassword,
            policy::Column::UpdatedAt,
        ];
        policy::Entity::insert(row)
            .on_conflict(OnConflict::column(policy::Column::ServerId).update_columns(columns).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save backups")?;
        Ok(())
    }

    async fn saved(&self, server_id: &str) -> Result<bool> {
        let row = policy::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot load backups")?;
        Ok(row.is_some_and(|row| row.saved))
    }

    async fn set_saved(&self, server_id: &str, saved: bool) -> Result<()> {
        policy::Entity::update_many()
            .col_expr(policy::Column::Saved, Expr::value(saved))
            .filter(policy::Column::ServerId.eq(server_id))
            .filter(policy::Column::Saved.ne(saved))
            .exec(&self.db)
            .await
            .or_internal("cannot save backups")?;
        Ok(())
    }

    async fn delete(&self, server_id: &str) -> Result<()> {
        policy::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot delete backups")?;
        Ok(())
    }

    async fn count_using(&self, target_id: &str) -> Result<u64> {
        policy::Entity::find()
            .filter(policy::Column::TargetId.eq(target_id))
            .count(&self.db)
            .await
            .or_internal("cannot count servers using the storage")
    }

    async fn active(&self) -> Result<Vec<BackupPolicy>> {
        let rows = policy::Entity::find()
            .filter(policy::Column::TargetId.is_not_null())
            .all(&self.db)
            .await
            .or_internal("cannot list servers that back up")?;
        Ok(rows.into_iter().map(BackupPolicy::from).collect())
    }

    async fn using(&self, target_id: &str) -> Result<Vec<BackupPolicy>> {
        let rows = policy::Entity::find()
            .filter(policy::Column::TargetId.eq(target_id))
            .all(&self.db)
            .await
            .or_internal("cannot list servers using the storage")?;
        Ok(rows.into_iter().map(BackupPolicy::from).collect())
    }
}

impl From<policy::Model> for BackupPolicy {
    fn from(row: policy::Model) -> Self {
        Self {
            server_id: row.server_id,
            target_id: row.target_id,
            keep_snapshots: u32::try_from(row.keep_snapshots).unwrap_or(1),
            after_stop: row.after_stop,
            sealed_password: row.sealed_password,
            updated_at: row.updated_at,
        }
    }
}
