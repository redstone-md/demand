use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_jobs` table.
pub struct CreateJobs;

impl MigrationName for CreateJobs {
    fn name(&self) -> &str {
        "m20270114_000001_jobs_create_jobs"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateJobs {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_jobs"]).await
    }
}
