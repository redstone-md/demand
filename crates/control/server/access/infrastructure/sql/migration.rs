use sea_orm_migration::prelude::*;

use super::entity::{grant, invite};
use crate::db::schema::{create_table, drop_tables};

/// Creates the grants and invites tables; one grant per grantor and grantee.
pub struct CreateAccessTables;

impl MigrationName for CreateAccessTables {
    fn name(&self) -> &str {
        "m20261218_000001_create_access_tables"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateAccessTables {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, grant::Entity).await?;
        create_table(manager, invite::Entity).await?;
        manager
            .create_index(
                Index::create()
                    .name("idx_access_grants_pair")
                    .table(Alias::new("access_grants"))
                    .col(Alias::new("grantor_id"))
                    .col(Alias::new("grantee_id"))
                    .unique()
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["access_invites", "access_grants"]).await
    }
}
