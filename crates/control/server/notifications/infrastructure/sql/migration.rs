use sea_orm_migration::prelude::*;

use super::entity::{channel, mark};
use crate::db::schema::{create_table, drop_tables};

/// Creates the channel and mark tables from their entities.
pub struct CreateNotifications;

impl MigrationName for CreateNotifications {
    fn name(&self) -> &str {
        "m20270112_000001_create_notifications"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateNotifications {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, channel::Entity).await?;
        create_table(manager, mark::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["notification_marks", "notification_channels"]).await
    }
}
