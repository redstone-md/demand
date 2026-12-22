use sea_orm_migration::prelude::*;

use super::entity::{limit, member};
use crate::db::schema::{create_table, drop_tables};

/// Creates the `libraries` and `library_servers` tables. Existing servers are under no limit.
pub struct CreateLibraries;

impl MigrationName for CreateLibraries {
    fn name(&self) -> &str {
        "m20270102_000001_create_libraries"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateLibraries {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, limit::Entity).await?;
        create_table(manager, member::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["library_servers", "libraries"]).await
    }
}

/// Drops the machine of a limit: every machine shares its memory by itself, and the servers keep the machine
/// their own settings name.
pub struct DropRoomMachine;

impl MigrationName for DropRoomMachine {
    fn name(&self) -> &str {
        "m20270107_000001_drop_room_machine"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for DropRoomMachine {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // A database created by this version never had it.
        if !manager.has_column("libraries", "machine_id").await? {
            return Ok(());
        }
        let drop = Table::alter().table(Alias::new("libraries")).drop_column(Alias::new("machine_id")).to_owned();
        manager.alter_table(drop).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let column = ColumnDef::new(Alias::new("machine_id")).string().to_owned();
        manager.alter_table(Table::alter().table(Alias::new("libraries")).add_column(column).to_owned()).await
    }
}
