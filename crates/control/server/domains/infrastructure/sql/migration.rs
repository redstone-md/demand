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
        create_table(manager, server_domain::Entity).await?;
        // One server per name in a zone. Rows that only hold records to delete use an empty zone and the
        // server's id as name, so they never collide.
        manager
            .create_index(
                Index::create()
                    .name("idx_server_domains_zone_name")
                    .table(server_domain::Entity)
                    .col(server_domain::Column::ZoneId)
                    .col(server_domain::Column::Name)
                    .unique()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_domains", "dns_zones"]).await
    }
}
