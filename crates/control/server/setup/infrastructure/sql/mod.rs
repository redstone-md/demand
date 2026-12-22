//! The setup record and user marks on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, DatabaseConnection, EntityTrait};
use voltrs::Result;

use entity::{mark, setup};

use crate::app::{ResultExt, now};
use crate::setup::domain::{Mark, MarkRepository, SetupCode, SetupRecord, SetupRepository, SetupStep};

/// The setup module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateSetup)]
}

const INSTANCE: &str = "instance";

pub struct SqlSetup {
    db: DatabaseConnection,
}

impl SqlSetup {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl SetupRepository for SqlSetup {
    async fn load(&self) -> Result<Option<SetupRecord>> {
        let row = setup::Entity::find_by_id(INSTANCE).one(&self.db).await.or_internal("cannot read the setup")?;
        Ok(row.map(|row| SetupRecord {
            code: row.code.as_deref().and_then(SetupCode::parse),
            founder_id: row.founder_id,
            step: SetupStep::parse(&row.step),
            finished_at: row.finished_at,
        }))
    }

    async fn save(&self, record: &SetupRecord) -> Result<()> {
        let row = setup::ActiveModel {
            id: Set(INSTANCE.to_owned()),
            code: Set(record.code.as_ref().map(SetupCode::to_string)),
            founder_id: Set(record.founder_id.clone()),
            step: Set(record.step.as_str().to_owned()),
            finished_at: Set(record.finished_at),
        };
        let columns = [setup::Column::Code, setup::Column::FounderId, setup::Column::Step, setup::Column::FinishedAt];
        setup::Entity::insert(row)
            .on_conflict(OnConflict::column(setup::Column::Id).update_columns(columns).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot save the setup")?;
        Ok(())
    }
}

pub struct SqlMarks {
    db: DatabaseConnection,
}

impl SqlMarks {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl MarkRepository for SqlMarks {
    async fn has(&self, user_id: &str, mark: Mark) -> Result<bool> {
        let key = (user_id.to_owned(), mark.as_str().to_owned());
        Ok(mark::Entity::find_by_id(key).one(&self.db).await.or_internal("cannot read the marks")?.is_some())
    }

    async fn set(&self, user_id: &str, mark: Mark) -> Result<()> {
        let row = mark::ActiveModel {
            user_id: Set(user_id.to_owned()),
            mark: Set(mark.as_str().to_owned()),
            set_at: Set(now()),
        };
        mark::Entity::insert(row)
            .on_conflict_do_nothing_on([mark::Column::UserId, mark::Column::Mark])
            .exec(&self.db)
            .await
            .or_internal("cannot save the mark")?;
        Ok(())
    }
}
