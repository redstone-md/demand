//! Bridges on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::Result;

use crate::app::ResultExt;
use crate::bridges::domain::{Bridge, BridgeMode, BridgeRepository, BridgeTransport};

/// The bridges module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateBridges)]
}

pub struct SqlBridges {
    db: DatabaseConnection,
}

impl SqlBridges {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<entity::Model> for Bridge {
    fn from(row: entity::Model) -> Self {
        Self {
            server_id: row.server_id,
            machine_id: row.machine_id,
            port: u16::try_from(row.port).unwrap_or_default(),
            transport: BridgeTransport::parse(&row.transport).unwrap_or_default(),
            mode: BridgeMode::parse(&row.mode).unwrap_or_default(),
            public_host: row.public_host,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl BridgeRepository for SqlBridges {
    async fn get(&self, server_id: &str) -> Result<Option<Bridge>> {
        let row = entity::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot load the bridge")?;
        Ok(row.map(Bridge::from))
    }

    async fn save(&self, bridge: &Bridge) -> Result<()> {
        let row = entity::ActiveModel {
            server_id: Set(bridge.server_id.clone()),
            machine_id: Set(bridge.machine_id.clone()),
            port: Set(i32::from(bridge.port)),
            transport: Set(bridge.transport.as_str().into()),
            mode: Set(bridge.mode.as_str().into()),
            public_host: Set(bridge.public_host.clone()),
            updated_at: Set(bridge.updated_at),
        };
        let columns = [
            entity::Column::MachineId,
            entity::Column::Port,
            entity::Column::Transport,
            entity::Column::Mode,
            entity::Column::PublicHost,
            entity::Column::UpdatedAt,
        ];
        let upsert = OnConflict::column(entity::Column::ServerId).update_columns(columns).to_owned();
        entity::Entity::insert(row).on_conflict(upsert).exec(&self.db).await.or_internal("cannot save the bridge")?;
        Ok(())
    }

    async fn delete(&self, server_id: &str) -> Result<()> {
        entity::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot delete the bridge")?;
        Ok(())
    }

    async fn on_machine(&self, machine_id: &str) -> Result<Vec<Bridge>> {
        let rows = entity::Entity::find()
            .filter(entity::Column::MachineId.eq(machine_id))
            .all(&self.db)
            .await
            .or_internal("cannot list the machine's bridges")?;
        Ok(rows.into_iter().map(Bridge::from).collect())
    }

    async fn all(&self) -> Result<Vec<Bridge>> {
        let rows = entity::Entity::find().all(&self.db).await.or_internal("cannot list bridges")?;
        Ok(rows.into_iter().map(Bridge::from).collect())
    }

    async fn port_user(&self, machine_id: &str, port: u16) -> Result<Option<String>> {
        let row = entity::Entity::find()
            .filter(entity::Column::MachineId.eq(machine_id))
            .filter(entity::Column::Port.eq(i32::from(port)))
            .one(&self.db)
            .await
            .or_internal("cannot check the bridge port")?;
        Ok(row.map(|row| row.server_id))
    }
}
