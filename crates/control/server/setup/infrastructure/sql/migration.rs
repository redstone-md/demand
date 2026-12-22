use sea_orm_migration::prelude::*;

use super::entity::{mark, setup};
use crate::db::schema::{create_table, drop_tables};

/// Creates the record of the instance's setup and the marks of its users. An instance that already has accounts
/// has no founder in the record, so nobody there meets the wizard.
pub struct CreateSetup;

impl MigrationName for CreateSetup {
    fn name(&self) -> &str {
        "m20270107_000001_create_setup"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateSetup {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, setup::Entity).await?;
        create_table(manager, mark::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["user_marks", "instance_setup"]).await
    }
}
