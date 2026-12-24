//! Jobs on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use self::entity::{Column, Entity};
use crate::app::ResultExt;
use crate::jobs::domain::{Job, JobKind, JobRepository};

const SAVE: &str = "cannot save the job";

/// The jobs module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateJobs)]
}

pub struct SqlJobs {
    db: DatabaseConnection,
}

impl SqlJobs {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl JobRepository for SqlJobs {
    async fn put(&self, job: &Job) -> Result<()> {
        let row = entity::ActiveModel {
            id: Set(job.id.clone()),
            server_id: Set(job.server_id.clone()),
            kind: Set(job.kind.as_str().to_owned()),
            name: Set(job.name.clone()),
            actor_id: Set(job.actor_id.clone()),
            create_machine: Set(job.create_machine),
            detail: Set(job.detail.clone()),
            made_at: Set(job.made_at),
        };
        // Only a knock takes the place of an earlier one, and what differs then is its time.
        let newer = OnConflict::column(Column::Id).update_column(Column::MadeAt).to_owned();
        Entity::insert(row).on_conflict(newer).exec_without_returning(&self.db).await.or_internal(SAVE)?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        Entity::delete_by_id(id).exec(&self.db).await.or_internal(SAVE)?;
        Ok(())
    }

    async fn delete_of(&self, server_id: &str, kinds: &[JobKind]) -> Result<()> {
        Entity::delete_many()
            .filter(Column::ServerId.eq(server_id))
            .filter(Column::Kind.is_in(kinds.iter().map(|kind| kind.as_str())))
            .exec(&self.db)
            .await
            .or_internal(SAVE)?;
        Ok(())
    }

    async fn all(&self) -> Result<Vec<Job>> {
        let rows = Entity::find().order_by_asc(Column::MadeAt).all(&self.db).await.or_internal("cannot load jobs")?;
        // A kind this version does not know was written by a newer one.
        Ok(rows
            .into_iter()
            .filter_map(|row| {
                Some(Job {
                    kind: JobKind::parse(&row.kind)?,
                    id: row.id,
                    server_id: row.server_id,
                    name: row.name,
                    actor_id: row.actor_id,
                    create_machine: row.create_machine,
                    detail: row.detail,
                    made_at: row.made_at,
                })
            })
            .collect())
    }
}
