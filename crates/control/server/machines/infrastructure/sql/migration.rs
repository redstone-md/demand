use sea_orm_migration::prelude::*;

use super::entity::{authority, machine, sample, token};
use crate::db::schema::{create_table, drop_tables};

/// Creates the machines, enrolment token and gateway authority tables from their entities.
pub struct CreateMachines;

impl MigrationName for CreateMachines {
    fn name(&self) -> &str {
        "m20261218_000001_create_machines"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateMachines {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, machine::Entity).await?;
        create_table(manager, token::Entity).await?;
        create_table(manager, authority::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["gateway_authority", "machine_tokens", "machines"]).await
    }
}

/// Creates the usage history table.
pub struct CreateMachineSamples;

impl MigrationName for CreateMachineSamples {
    fn name(&self) -> &str {
        "m20261219_000001_create_machine_samples"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateMachineSamples {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, sample::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["machine_samples"]).await
    }
}
