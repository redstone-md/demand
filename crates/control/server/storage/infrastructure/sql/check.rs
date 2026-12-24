//! How checks of backups ended, per server and snapshot.

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use super::entity::check;
use crate::app::ResultExt;
use crate::storage::domain::{BackupCheck, CheckProblem, CheckRepository};

pub struct SqlChecks {
    db: DatabaseConnection,
}

impl SqlChecks {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<check::Model> for BackupCheck {
    fn from(row: check::Model) -> Self {
        Self {
            server_id: row.server_id,
            snapshot_id: row.snapshot_id,
            checked_at: row.checked_at,
            // A problem this version does not know is still one.
            problem: row.problem.map(|text| CheckProblem::parse(&text).unwrap_or(CheckProblem::Damaged)),
            detail: row.detail,
        }
    }
}

#[async_trait]
impl CheckRepository for SqlChecks {
    async fn save(&self, value: &BackupCheck) -> Result<()> {
        let row = check::ActiveModel {
            server_id: Set(value.server_id.clone()),
            snapshot_id: Set(value.snapshot_id.clone()),
            checked_at: Set(value.checked_at),
            problem: Set(value.problem.map(|problem| problem.as_str().to_owned())),
            detail: Set(value.detail.clone()),
        };
        check::Entity::delete_many()
            .filter(check::Column::ServerId.eq(&value.server_id))
            .filter(check::Column::SnapshotId.eq(""))
            .exec(&self.db)
            .await
            .or_internal("cannot save the backup check")?;
        let key = [check::Column::ServerId, check::Column::SnapshotId];
        let columns = [check::Column::CheckedAt, check::Column::Problem, check::Column::Detail];
        check::Entity::insert(row)
            .on_conflict(OnConflict::columns(key).update_columns(columns).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save the backup check")?;
        Ok(())
    }

    async fn of_server(&self, server_id: &str) -> Result<Vec<BackupCheck>> {
        let rows = check::Entity::find()
            .filter(check::Column::ServerId.eq(server_id))
            .order_by_desc(check::Column::CheckedAt)
            .all(&self.db)
            .await
            .or_internal("cannot load the backup checks")?;
        Ok(rows.into_iter().map(BackupCheck::from).collect())
    }

    async fn all(&self) -> Result<Vec<BackupCheck>> {
        let rows = check::Entity::find()
            .order_by_desc(check::Column::CheckedAt)
            .all(&self.db)
            .await
            .or_internal("cannot load the backup checks")?;
        Ok(rows.into_iter().map(BackupCheck::from).collect())
    }

    async fn retain(&self, server_id: &str, snapshots: &[String]) -> Result<()> {
        check::Entity::delete_many()
            .filter(check::Column::ServerId.eq(server_id))
            .filter(check::Column::SnapshotId.ne(""))
            .filter(check::Column::SnapshotId.is_not_in(snapshots.iter().cloned()))
            .exec(&self.db)
            .await
            .or_internal("cannot drop old backup checks")?;
        Ok(())
    }

    async fn forget(&self, server_id: &str) -> Result<()> {
        check::Entity::delete_many()
            .filter(check::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot drop the backup checks")?;
        Ok(())
    }
}
