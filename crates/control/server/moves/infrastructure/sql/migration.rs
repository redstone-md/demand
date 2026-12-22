use sea_orm_migration::prelude::*;

use super::entity::{copy, home};
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_homes` and `server_copies` tables. A server without a row is at home where its settings
/// say and has no copies.
pub struct CreateMoves;

impl MigrationName for CreateMoves {
    fn name(&self) -> &str {
        "m20270110_000001_moves_create_homes"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateMoves {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, home::Entity).await?;
        create_table(manager, copy::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_copies", "server_homes"]).await
    }
}
