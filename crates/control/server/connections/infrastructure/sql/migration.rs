use sea_orm_migration::prelude::*;

use super::entities::{client, grant};
use crate::db::schema::{create_table, drop_tables};

/// Creates the tables of connected apps from their entities.
pub struct CreateConnections;

impl MigrationName for CreateConnections {
    fn name(&self) -> &str {
        "m20270120_000001_create_connections"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateConnections {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, client::Entity).await?;
        create_table(manager, grant::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["connection_grants", "connection_clients"]).await
    }
}
