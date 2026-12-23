//! The columns of what waiting players see.

use sea_orm_migration::prelude::*;

const TABLE: &str = "server_bridges";
const COLUMNS: [(&str, &str); 3] = [("island", "cherry"), ("waiting_title", ""), ("waiting_hint", "")];

/// Bridges already saved keep the only island there was, without words.
pub struct AddWaitingRoom;

impl MigrationName for AddWaitingRoom {
    fn name(&self) -> &str {
        "m20270113_000001_bridges_add_waiting_room"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for AddWaitingRoom {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (name, default) in COLUMNS {
            if !manager.has_column(TABLE, name).await? {
                let column = ColumnDef::new(Alias::new(name)).string().not_null().default(default).to_owned();
                manager.alter_table(Table::alter().table(Alias::new(TABLE)).add_column(column).to_owned()).await?;
            }
        }
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for (name, _) in COLUMNS {
            let drop = Table::alter().table(Alias::new(TABLE)).drop_column(Alias::new(name)).to_owned();
            manager.alter_table(drop).await?;
        }
        Ok(())
    }
}
