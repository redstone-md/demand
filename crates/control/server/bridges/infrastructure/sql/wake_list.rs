//! The columns of who may start a sleeping server.

use sea_orm_migration::prelude::*;

use crate::bridges::domain::{WakeList, Wakers};

const TABLE: &str = "server_bridges";
const LISTS: [&str; 2] = ["wake_listed", "wake_whitelist"];

/// Bridges already saved take everybody's knock, as before.
pub struct AddWakeList;

impl MigrationName for AddWakeList {
    fn name(&self) -> &str {
        "m20270125_000001_bridges_add_wake_list"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddWakeList {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let wakers = ColumnDef::new(Alias::new("wakers")).string().not_null().default("anyone").to_owned();
        let lists = LISTS.map(|name| (name, ColumnDef::new(Alias::new(name)).text().null().to_owned()));
        for (name, column) in [("wakers", wakers)].into_iter().chain(lists) {
            if !manager.has_column(TABLE, name).await? {
                manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(column).to_owned()).await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for name in LISTS.into_iter().chain(["wakers"]) {
            let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new(name)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}

/// No player's name or id has a space.
pub fn written(players: &[String]) -> Option<String> {
    (!players.is_empty()).then(|| players.join(" "))
}

pub fn read(wakers: &str, listed: Option<&str>, whitelist: Option<&str>) -> WakeList {
    let players = |text: Option<&str>| {
        text.unwrap_or_default().split(' ').filter(|it| !it.is_empty()).map(str::to_owned).collect()
    };
    WakeList {
        wakers: Wakers::parse(wakers).unwrap_or_default(),
        listed: players(listed),
        whitelist: players(whitelist),
    }
}
