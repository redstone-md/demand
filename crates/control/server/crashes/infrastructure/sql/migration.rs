use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_crashes` table from its entity.
pub struct CreateCrashes;

impl MigrationName for CreateCrashes {
    fn name(&self) -> &str {
        "m20270104_000002_create_server_crashes"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateCrashes {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_crashes"]).await
    }
}
