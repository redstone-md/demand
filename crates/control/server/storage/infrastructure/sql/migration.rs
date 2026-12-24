use sea_orm_migration::prelude::*;

use super::entity::{check, policy, target, usage};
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

/// Adds the table of repository sizes per target and server, for space and quotas.
pub struct CreateUsage;

impl MigrationName for CreateUsage {
    fn name(&self) -> &str {
        "m20261218_000001_create_storage_usage"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateUsage {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, usage::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["storage_usage"]).await
    }
}

/// Adds whether the latest snapshot of a server holds everything on its machine.
pub struct AddSaved;

impl MigrationName for AddSaved {
    fn name(&self) -> &str {
        "m20270106_000002_add_server_backup_saved"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddSaved {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("server_backups", "saved").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("saved")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("server_backups")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("server_backups")).drop_column(Alias::new("saved")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds the table of how checks of backups ended.
pub struct CreateChecks;

impl MigrationName for CreateChecks {
    fn name(&self) -> &str {
        "m20270111_000001_create_backup_checks"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateChecks {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, check::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["backup_checks"]).await
    }
}
