use sea_orm_migration::prelude::*;

use super::{entity, entrance};
use crate::db::schema::{create_table, drop_tables};

/// Creates the `server_bridges` table from its entity.
pub struct CreateBridges;

impl MigrationName for CreateBridges {
    fn name(&self) -> &str {
        "m20261227_000001_create_server_bridges"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateBridges {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["server_bridges"]).await
    }
}

/// Adds the number of links and the PROXY protocol switch, and reads every bridge as reached over links:
/// the bridge no longer dials game machines.
pub struct AddLinks;

impl MigrationName for AddLinks {
    fn name(&self) -> &str {
        "m20261228_000001_add_bridge_links"
    }
}

const TABLE: &str = "server_bridges";

#[async_trait::async_trait]
impl MigrationTrait for AddLinks {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // `CreateBridges` builds the table from the current entity, so a new database already has these.
        if !manager.has_column(TABLE, "links").await? {
            let links = ColumnDef::new(Alias::new("links")).integer().not_null().default(2).to_owned();
            manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(links).to_owned()).await?;
        }
        if !manager.has_column(TABLE, "proxy_protocol").await? {
            let proxy = ColumnDef::new(Alias::new("proxy_protocol")).boolean().not_null().default(false).to_owned();
            manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(proxy).to_owned()).await?;
        }
        let tunnel = Query::update()
            .table(Alias::new(TABLE))
            .value(Alias::new("mode"), "tunnel")
            .and_where(Expr::col(Alias::new("mode")).eq("direct"))
            .to_owned();
        manager.exec_stmt(tunnel).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // One column per statement: SQLite cannot drop two in one ALTER TABLE.
        for column in ["proxy_protocol", "links"] {
            let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new(column)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}

/// Lets a knock create the machine of a server that has none; off for every bridge already saved.
pub struct AddCreateMachine;

impl MigrationName for AddCreateMachine {
    fn name(&self) -> &str {
        "m20261231_000003_add_bridge_create_machine"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddCreateMachine {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column(TABLE, "create_machine").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("create_machine")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new("create_machine")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds the language of what players read, and how long the last start took. Bridges already saved keep
/// English, the only language until now.
pub struct AddPlayerTexts;

impl MigrationName for AddPlayerTexts {
    fn name(&self) -> &str {
        "m20270103_000001_add_bridge_player_texts"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddPlayerTexts {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let columns = [
            ("language", ColumnDef::new(Alias::new("language")).string().not_null().default("en").to_owned()),
            ("start_seconds", ColumnDef::new(Alias::new("start_seconds")).integer().not_null().default(0).to_owned()),
        ];
        for (name, column) in columns {
            if !manager.has_column(TABLE, name).await? {
                manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(column).to_owned()).await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for column in ["start_seconds", "language"] {
            let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new(column)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}

/// Adds entrances, and which bridges are a server's address there. A bridge already saved is not one, and wakes.
pub struct AddEntrances;

impl MigrationName for AddEntrances {
    fn name(&self) -> &str {
        "m20270110_000002_moves_add_entrances"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddEntrances {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entrance::Entity).await?;
        for (name, default) in [("entrance", false), ("wakes", true)] {
            if !manager.has_column(TABLE, name).await? {
                let column = ColumnDef::new(Alias::new(name)).boolean().not_null().default(default).to_owned();
                manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(column).to_owned()).await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for column in ["wakes", "entrance"] {
            let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new(column)).to_owned();
            manager.alter_table(drop).await?;
        }
        drop_tables(manager, &["entrances"]).await
    }
}
