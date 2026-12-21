//! Repository sizes per target and server.

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::Result;

use super::entity::usage;
use crate::app::{ResultExt, now};
use crate::storage::domain::UsageRepository;

pub struct SqlUsage {
    db: DatabaseConnection,
}

impl SqlUsage {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UsageRepository for SqlUsage {
    async fn record(&self, target_id: &str, server_id: &str, bytes: u64) -> Result<()> {
        let row = usage::ActiveModel {
            target_id: Set(target_id.to_owned()),
            server_id: Set(server_id.to_owned()),
            bytes: Set(i64::try_from(bytes).unwrap_or(i64::MAX)),
            updated_at: Set(now()),
        };
        let key = [usage::Column::TargetId, usage::Column::ServerId];
        let columns = [usage::Column::Bytes, usage::Column::UpdatedAt];
        usage::Entity::insert(row)
            .on_conflict(OnConflict::columns(key).update_columns(columns).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save the storage usage")?;
        Ok(())
    }

    async fn total(&self, target_id: &str) -> Result<u64> {
        // Summed here rather than in SQL: SUM's type differs between SQLite, PostgreSQL and MySQL.
        let rows = usage::Entity::find()
            .filter(usage::Column::TargetId.eq(target_id))
            .all(&self.db)
            .await
            .or_internal("cannot read the storage usage")?;
        Ok(rows.iter().map(|row| u64::try_from(row.bytes).unwrap_or_default()).sum())
    }

    async fn of(&self, target_id: &str, server_id: &str) -> Result<Option<u64>> {
        let row = usage::Entity::find()
            .filter(usage::Column::TargetId.eq(target_id))
            .filter(usage::Column::ServerId.eq(server_id))
            .one(&self.db)
            .await
            .or_internal("cannot read the storage usage")?;
        Ok(row.map(|row| u64::try_from(row.bytes).unwrap_or_default()))
    }

    async fn forget(&self, server_id: &str) -> Result<()> {
        usage::Entity::delete_many()
            .filter(usage::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot clear the storage usage")?;
        Ok(())
    }
}
