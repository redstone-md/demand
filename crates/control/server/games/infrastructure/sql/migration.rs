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

/// Adds `eggs.origin` to databases created before it existed; new databases get it from the entity.
pub struct AddEggOrigin;

impl MigrationName for AddEggOrigin {
    fn name(&self) -> &str {
        "m20261217_000003_add_egg_origin"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddEggOrigin {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("eggs", "origin").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("origin")).string().not_null().default("imported").to_owned();
        manager.alter_table(Table::alter().table(Alias::new("eggs")).add_column(column).to_owned()).await
    }

    /// Keeps the column: on databases created after it existed, `CreateEggs` made it, and dropping it here
    /// would turn every built-in egg and copy into an imported one when `up` runs again.
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
