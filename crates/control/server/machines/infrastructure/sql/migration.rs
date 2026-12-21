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

/// Lets the owner offer a machine to automatic placement; off for every machine already enrolled.
pub struct AddAutoPlacement;

impl MigrationName for AddAutoPlacement {
    fn name(&self) -> &str {
        "m20261231_000002_add_machine_auto_placement"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddAutoPlacement {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("machines", "auto_placement").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("auto_placement")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("machines")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("machines")).drop_column(Alias::new("auto_placement")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Offers every machine enrolled so far to automatic placement, which new ones are from the start. Cloud
/// machines are left out where machines are picked.
pub struct OfferMachines;

impl MigrationName for OfferMachines {
    fn name(&self) -> &str {
        "m20270106_000001_offer_machines"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for OfferMachines {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let offer = Query::update().table(Alias::new("machines")).value(Alias::new("auto_placement"), true).to_owned();
        manager.exec_stmt(offer).await
    }

    /// Which machines were offered before is not known any more, so all stay offered.
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
