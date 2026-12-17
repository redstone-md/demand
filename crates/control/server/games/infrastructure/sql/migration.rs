use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `eggs` table from its entity.
pub struct CreateEggs;

impl MigrationName for CreateEggs {
    fn name(&self) -> &str {
        "m20261217_000001_create_eggs"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateEggs {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["eggs"]).await
    }
}
