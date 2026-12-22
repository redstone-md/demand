use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_packs` table from its entity.
pub struct CreatePacks;

impl MigrationName for CreatePacks {
    fn name(&self) -> &str {
        "m20270106_000001_create_server_packs"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreatePacks {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_packs"]).await
    }
}
