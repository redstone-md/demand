use sea_orm_migration::prelude::*;

use super::entity;
use crate::db::schema::{create_table, drop_tables};

/// Creates the `servers` table from its entity.
pub struct CreateServers;

impl MigrationName for CreateServers {
    fn name(&self) -> &str {
        "m20261217_000002_create_servers"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for CreateServers {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        create_table(manager, entity::Entity).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        drop_tables(manager, &["servers"]).await
    }
}

/// Adds the machine a server runs on and the port it is published on.
pub struct AddPlacement;

impl MigrationName for AddPlacement {
    fn name(&self) -> &str {
        "m20261220_000001_add_server_placement"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddPlacement {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        // `CreateServers` builds the table from the current entity, so a new database already has these.
        if manager.has_column("servers", "machine_id").await? {
            return Ok(());
        }
        let servers = Alias::new("servers");
        // One column per statement: SQLite cannot add two in one ALTER TABLE.
        manager
            .alter_table(
                Table::alter()
                    .table(servers.clone())
                    .add_column(ColumnDef::new(Alias::new("machine_id")).string().null())
                    .to_owned(),
            )
            .await?;
        manager
            .alter_table(
                Table::alter()
                    .table(servers.clone())
                    .add_column(ColumnDef::new(Alias::new("port")).integer().not_null().default(25565))
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create().name("idx_servers_machine_id").table(servers).col(Alias::new("machine_id")).to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let servers = Alias::new("servers");
        manager.drop_index(Index::drop().name("idx_servers_machine_id").table(servers.clone()).to_owned()).await?;
        for column in ["port", "machine_id"] {
            manager
                .alter_table(Table::alter().table(servers.clone()).drop_column(Alias::new(column)).to_owned())
                .await?;
        }
        Ok(())
    }
}

/// Marks servers whose machine Demand creates in the owner's cheapest cloud.
pub struct AddAutoPlacement;

impl MigrationName for AddAutoPlacement {
    fn name(&self) -> &str {
        "m20261222_000002_add_server_auto_placement"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddAutoPlacement {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "auto_placed").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("auto_placed")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("auto_placed")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds the minutes without players after which a server stops by itself.
pub struct AddIdleAfter;

impl MigrationName for AddIdleAfter {
    fn name(&self) -> &str {
        "m20261223_000001_add_server_idle_after"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddIdleAfter {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "idle_after").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("idle_after")).integer().not_null().default(10).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("idle_after")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds what an idle stop does to the machine (sleep, release, or empty for the default), and the mark of
/// a wake that placed the server but has not restored its backup yet.
pub struct AddIdlePolicy;

impl MigrationName for AddIdlePolicy {
    fn name(&self) -> &str {
        "m20261231_000001_add_server_idle_policy"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddIdlePolicy {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let columns = [
            ColumnDef::new(Alias::new("idle_policy")).string().not_null().default("").to_owned(),
            ColumnDef::new(Alias::new("restore_pending")).boolean().not_null().default(false).to_owned(),
        ];
        for column in columns {
            if manager.has_column("servers", &column.get_column_name()).await? {
                continue;
            }
            manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await?;
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for name in ["idle_policy", "restore_pending"] {
            let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new(name)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}

/// Adds whether the owner accepted the Minecraft EULA for the server.
pub struct AddEula;

impl MigrationName for AddEula {
    fn name(&self) -> &str {
        "m20261231_000004_add_server_eula"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddEula {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "eula_accepted").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("eula_accepted")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("eula_accepted")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds whether an automatic server's machine is bought as spot.
pub struct AddAutoSpot;

impl MigrationName for AddAutoSpot {
    fn name(&self) -> &str {
        "m20270105_000002_add_server_auto_spot"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddAutoSpot {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "auto_spot").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("auto_spot")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("auto_spot")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds whether Demand starts a server again after a crash.
pub struct AddAutoRestart;

impl MigrationName for AddAutoRestart {
    fn name(&self) -> &str {
        "m20270104_000001_add_server_auto_restart"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddAutoRestart {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "auto_restart").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("auto_restart")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("auto_restart")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds whether an automatic server runs only in the cloud.
pub struct AddAutoCloud;

impl MigrationName for AddAutoCloud {
    fn name(&self) -> &str {
        "m20270106_000001_add_server_auto_cloud"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddAutoCloud {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "auto_cloud").await? {
            return Ok(());
        }
        let column = ColumnDef::new(Alias::new("auto_cloud")).boolean().not_null().default(false).to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("auto_cloud")).to_owned();
        manager.alter_table(drop).await
    }
}

/// Adds the ports the owner opened.
pub struct AddOwnPorts;

impl MigrationName for AddOwnPorts {
    fn name(&self) -> &str {
        "m20270121_000001_add_server_own_ports"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddOwnPorts {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        if manager.has_column("servers", "own_ports").await? {
            return Ok(());
        }
        // Without a default, which MySQL refuses for text.
        let column = ColumnDef::new(Alias::new("own_ports")).text().null().to_owned();
        manager.alter_table(Table::alter().table(Alias::new("servers")).add_column(column).to_owned()).await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let drop = Table::alter().table(Alias::new("servers")).drop_column(Alias::new("own_ports")).to_owned();
        manager.alter_table(drop).await
    }
}
