use sea_orm_migration::prelude::*;

use super::entity::{server_domain, zone};
use crate::db::schema::{create_table, drop_tables};

/// Creates the DNS zone and server domain tables from their entities.
pub struct CreateDomains;

impl MigrationName for CreateDomains {
    fn name(&self) -> &str {
        "m20261230_000001_create_domains"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateDomains {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, zone::Entity).await?;
        create_table(manager, server_domain::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_domains", "dns_zones"]).await
    }
}
