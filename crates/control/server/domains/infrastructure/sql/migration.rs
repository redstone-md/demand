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
        create_names(manager).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_names", "dns_zones"]).await
    }
}

/// The table of names with one server per name in a zone. Rows that only hold records to delete use an empty zone
/// and their id as name, so they never collide.
async fn create_names(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    create_table(manager, server_domain::Entity).await?;
    manager
        .create_index(
            Index::create()
                .name("idx_server_names_zone_name")
                .table(server_domain::Entity)
                .col(server_domain::Column::ZoneId)
                .col(server_domain::Column::Name)
                .unique()
                .to_owned(),
        )
        .await
}

const OLD: &str = "server_domains";
const KEPT: [&str; 8] =
    ["zone_id", "name", "record_ids", "applied_address", "status", "message", "retired", "updated_at"];

/// Lets a server have several names: they move from a table with one row per server to `server_names`. A name
/// keeps the server's id as its own, which marks its records at the provider.
pub struct SeveralNames;

impl MigrationName for SeveralNames {
    fn name(&self) -> &str {
        "m20270120_000002_domains_several_names"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for SeveralNames {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // `CreateDomains` builds the table from the current entity, so a new database already has it.
        if !manager.has_table(OLD).await? {
            return Ok(());
        }
        create_names(manager).await?;
        copy_names(manager).await?;
        drop_tables(manager, &[OLD]).await
    }

    /// The names stay where they are: the old table has no room for all of them.
    async fn down(&self, _: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}

async fn copy_names(manager: &SchemaManager<'_>) -> Result<(), DbErr> {
    let columns = |ids: [&'static str; 2]| ids.into_iter().chain(KEPT).map(Alias::new).collect::<Vec<_>>();
    let rows = Query::select().columns(columns(["server_id", "server_id"])).from(Alias::new(OLD)).to_owned();
    let mut insert = Query::insert();
    insert.into_table(server_domain::Entity).columns(columns(["id", "server_id"]));
    insert.select_from(rows).map_err(|error| DbErr::Migration(error.to_string()))?;
    manager.exec_stmt(insert).await
}
