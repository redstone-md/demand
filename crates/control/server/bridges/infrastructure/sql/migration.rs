use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_bridges` table from its entity.
pub struct CreateBridges;

impl MigrationName for CreateBridges {
    fn name(&self) -> &str {
        "m20261227_000001_create_server_bridges"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateBridges {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_bridges"]).await
    }
}
