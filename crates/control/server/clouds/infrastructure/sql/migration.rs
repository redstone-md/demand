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
