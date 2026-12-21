use sea_orm_migration::prelude::*;

use super::entity::{account, budget, machine, usage};
use crate::db::schema::{create_table, drop_tables};

/// Creates the cloud account and cloud machine tables from their entities.
pub struct CreateClouds;

impl MigrationName for CreateClouds {
    fn name(&self) -> &str {
        "m20261221_000001_create_clouds"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateClouds {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, account::Entity).await?;
        create_table(manager, machine::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["cloud_machines", "cloud_accounts"]).await
    }
}

/// Creates the usage and budget tables that estimate what cloud machines cost.
pub struct CreateSpend;

impl MigrationName for CreateSpend {
    fn name(&self) -> &str {
        "m20261222_000001_create_cloud_spend"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateSpend {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, usage::Entity).await?;
        create_table(manager, budget::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["cloud_budgets", "cloud_usage"]).await
    }
}

/// Adds how a machine is bought, the zone its spot price is for, and when the cloud took it back.
pub struct AddMarket;

impl MigrationName for AddMarket {
    fn name(&self) -> &str {
        "m20270105_000001_add_cloud_machine_market"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddMarket {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let columns = [
            ColumnDef::new(Alias::new("market")).string().not_null().default("ondemand").to_owned(),
            ColumnDef::new(Alias::new("zone")).string().not_null().default("").to_owned(),
            ColumnDef::new(Alias::new("interrupted_at")).big_integer().null().to_owned(),
        ];
        for column in columns {
            // A new database already has them: `CreateClouds` builds the table from the current entity.
            if manager.has_column("cloud_machines", &column.get_column_name()).await? {
                continue;
            }
            manager
                .alter_table(Table::alter().table(Alias::new("cloud_machines")).add_column(column).to_owned())
                .await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for name in ["market", "zone", "interrupted_at"] {
            let drop = Table::alter().table(Alias::new("cloud_machines")).drop_column(Alias::new(name)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}
