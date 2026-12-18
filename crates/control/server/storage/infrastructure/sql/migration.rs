use sea_orm_migration::prelude::*;

use super::entity::{policy, target};
use crate::db::schema::{create_table, drop_tables};

/// Creates the storage target and server backup settings tables from their entities.
pub struct CreateStorage;

impl MigrationName for CreateStorage {
    fn name(&self) -> &str {
        "m20261223_000001_create_storage"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateStorage {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, target::Entity).await?;
        create_table(manager, policy::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_backups", "storage_targets"]).await
    }
}
