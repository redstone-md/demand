use sea_orm_migration::prelude::*;

use super::entity::{choice, digest, invite, player, server, texture, token};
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

const SERVERS: &str = "launcher_servers";
const OWN: [&str; 2] = ["own_resource_packs", "own_shaders"];

/// Adds what owners choose about mods, resource packs and shaders. Players of servers already listed keep theirs.
pub struct AddChoices;

impl MigrationName for AddChoices {
    fn name(&self) -> &str {
        "m20270118_000001_launcher_add_choices"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddChoices {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for name in OWN {
            if !manager.has_column(SERVERS, name).await? {
                let column = ColumnDef::new(Alias::new(name)).boolean().not_null().default(true).to_owned();
                manager.alter_table(Table::alter().table(Alias::new(SERVERS)).add_column(column).to_owned()).await?;
            }
        }
        create_table(manager, choice::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for name in OWN {
            let drop = Table::alter().table(Alias::new(SERVERS)).drop_column(Alias::new(name)).to_owned();
            manager.alter_table(drop).await?;
        }
        drop_tables(manager, &["launcher_mods"]).await
    }
}

const SCENE: &str = "scene";

/// Adds the landscape an owner chose for a server.
pub struct AddScene;

impl MigrationName for AddScene {
    fn name(&self) -> &str {
        "m20270123_000001_launcher_add_scene"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddScene {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column(SERVERS, SCENE).await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new(SCENE)).string().null().to_owned();
        manager.alter_table(Table::alter().table(Alias::new(SERVERS)).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.alter_table(Table::alter().table(Alias::new(SERVERS)).drop_column(Alias::new(SCENE)).to_owned()).await
    }
}
