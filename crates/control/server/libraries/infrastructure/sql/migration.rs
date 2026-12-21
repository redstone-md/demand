use sea_orm_migration::prelude::*;

use super::entity::{library, member};
use crate::db::schema::{create_table, drop_tables};

/// Creates the `libraries` and `library_servers` tables. Existing servers are in no library.
pub struct CreateLibraries;

impl MigrationName for CreateLibraries {
    fn name(&self) -> &str {
        "m20270102_000001_create_libraries"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateLibraries {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, library::Entity).await?;
        create_table(manager, member::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["library_servers", "libraries"]).await
    }
}
