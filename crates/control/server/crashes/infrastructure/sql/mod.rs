//! Crashes on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use crate::app::ResultExt;
use crate::crashes::domain::{Crash, CrashRepository, CrashStage};

/// The crashes module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateCrashes)]
}

pub struct SqlCrashes {
    db: DatabaseConnection,
}

impl SqlCrashes {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn rows(&self, server_id: &str) -> Result<Vec<entity::Model>> {
        entity::Entity::find()
            .filter(entity::Column::ServerId.eq(server_id))
            .order_by_desc(entity::Column::AtMs)
            .all(&self.db)
            .await
            .or_internal("cannot read the crashes")
    }
}

impl From<entity::Model> for Crash {
    fn from(row: entity::Model) -> Self {
        Self {
            server_id: row.server_id,
            at_ms: row.at_ms,
            stage: CrashStage::parse(&row.stage),
            exit_code: row.exit_code,
            oom_killed: row.oom_killed,
            uptime_seconds: u64::try_from(row.uptime_seconds).unwrap_or_default(),
            lines: serde_json::from_str(&row.lines).unwrap_or_default(),
            error: row.error,
        }
    }
}

#[async_trait]
impl CrashRepository for SqlCrashes {
    async fn record(&self, crash: &Crash, keep: u64) -> Result<()> {
        let row = entity::ActiveModel {
            server_id: Set(crash.server_id.clone()),
            at_ms: Set(crash.at_ms),
            stage: Set(crash.stage.as_str().into()),
            exit_code: Set(crash.exit_code),
            oom_killed: Set(crash.oom_killed),
            uptime_seconds: Set(i64::try_from(crash.uptime_seconds).unwrap_or(i64::MAX)),
            lines: Set(serde_json::to_string(&crash.lines).unwrap_or_else(|_| "[]".into())),
            error: Set(crash.error.clone()),
        };
        let key = [entity::Column::ServerId, entity::Column::AtMs];
        // The agent repeats its last crash on every session. Written over itself rather than ignored, since an
        // ignored insert is an error in SeaORM.
        entity::Entity::insert(row)
            .on_conflict(OnConflict::columns(key).update_column(entity::Column::Error).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save the crash")?;
        let rows = self.rows(&crash.server_id).await?;
        if let Some(oldest_kept) = rows.get(keep.saturating_sub(1) as usize) {
            entity::Entity::delete_many()
                .filter(entity::Column::ServerId.eq(crash.server_id.as_str()))
                .filter(entity::Column::AtMs.lt(oldest_kept.at_ms))
                .exec(&self.db)
                .await
                .or_internal("cannot drop old crashes")?;
        }
        Ok(())
    }

    async fn list(&self, server_id: &str) -> Result<Vec<Crash>> {
        Ok(self.rows(server_id).await?.into_iter().map(Crash::from).collect())
    }

    async fn forget(&self, server_id: &str) -> Result<()> {
        entity::Entity::delete_many()
            .filter(entity::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot clear the crashes")?;
        Ok(())
    }
}
