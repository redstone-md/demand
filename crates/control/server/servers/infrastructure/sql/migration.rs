use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `servers` table from its entity.
pub struct CreateServers;

impl MigrationName for CreateServers {
    fn name(&self) -> &str {
        "m20261217_000002_create_servers"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateServers {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["servers"]).await
    }
}
