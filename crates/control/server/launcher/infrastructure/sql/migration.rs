use sea_orm_migration::prelude::*;

use super::entity::{digest, invite, player, server, texture, token};
use crate::db::schema::{create_table, drop_tables};

/// Creates the launcher's tables from their entities.
pub struct CreateLauncher;

impl MigrationName for CreateLauncher {
    fn name(&self) -> &str {
        "m20270112_000001_create_launcher"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateLauncher {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, player::Entity).await?;
        create_table(manager, invite::Entity).await?;
        create_table(manager, token::Entity).await?;
        create_table(manager, server::Entity).await?;
        create_table(manager, digest::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let tables =
            ["launcher_digests", "launcher_servers", "launcher_tokens", "launcher_invites", "launcher_players"];
        drop_tables(manager, &tables).await
    }
}

/// Creates the table of skins and capes from its entity.
pub struct CreateTextures;

impl MigrationName for CreateTextures {
    fn name(&self) -> &str {
        "m20270114_000001_create_launcher_textures"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateTextures {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, texture::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["launcher_textures"]).await
    }
}
