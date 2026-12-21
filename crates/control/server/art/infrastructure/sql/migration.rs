use sea_orm_migration::prelude::*;
use sea_orm_migration::sea_orm::{ConnectionTrait, DatabaseBackend};

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `custom_art` table from its entity.
pub struct CreateCustomArt;

impl MigrationName for CreateCustomArt {
    fn name(&self) -> &str {
        "m20270102_000001_create_custom_art"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateCustomArt {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await?;
        if manager.get_database_backend() == DatabaseBackend::MySql {
            // A plain BLOB ends at 64 KiB there.
            let widen = "ALTER TABLE custom_art MODIFY content MEDIUMBLOB NULL";
            manager.get_connection().execute_unprepared(widen).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["custom_art"]).await
    }
}
