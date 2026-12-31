//! Bridges on SQLite, PostgreSQL and MySQL.

mod entity;
mod entrance;
mod extra;
mod migration;
#[cfg(test)]
mod tests;
mod waiting_room;
mod wake_list;

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::Result;

use crate::app::ResultExt;
use crate::bridges::domain::{
    Bridge, BridgeRepository, BridgeTransport, DEFAULT_LINKS, ExtraBridge, Island, MAX_LINKS, WaitingRoom, WakeList,
    Wakers,
};
use crate::mail::Lang;

/// What the `mode` column holds: every bridge is reached over links now; rows saved as "direct" read the
/// same.
const MODE: &str = "tunnel";

/// The bridges module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateBridges),
        Box::new(migration::AddLinks),
        Box::new(migration::AddCreateMachine),
        Box::new(migration::AddPlayerTexts),
        Box::new(migration::AddEntrances),
        Box::new(waiting_room::AddWaitingRoom),
        Box::new(wake_list::AddWakeList),
        Box::new(extra::AddExtraBridges),
        Box::new(extra::AddCountries),
    ]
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
            links: u8::try_from(row.links)
                .ok()
                .filter(|links| (1..=MAX_LINKS).contains(links))
                .unwrap_or(DEFAULT_LINKS),
            proxy_protocol: row.proxy_protocol,
            create_machine: row.create_machine,
            public_host: row.public_host,
            language: Lang::from_locale(&row.language),
            start_seconds: u32::try_from(row.start_seconds).unwrap_or_default(),
            entrance: row.entrance,
            extra: None,
            countries: Vec::new(),
            wakes: row.wakes,
            waiting_room: WaitingRoom {
                island: Island::parse(&row.island).unwrap_or_default(),
                title: row.waiting_title,
                hint: row.waiting_hint,
            },
            wake_list: wake_list::read(&row.wakers, row.wake_listed.as_deref(), row.wake_whitelist.as_deref()),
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

    async fn of_server(&self, server_id: &str) -> Result<Vec<Bridge>> {
        let Some(first) = self.get(server_id).await? else { return Ok(Vec::new()) };
        let extras = self.extras(Some((extra::Column::ServerId, server_id))).await?;
        let extras: Vec<Bridge> = extras.into_iter().map(|extra| extra.beside(&first)).collect();
        Ok(std::iter::once(first).chain(extras).collect())
    }

    async fn save_extra(&self, extra: &ExtraBridge) -> Result<()> {
        self.put_extra(extra).await
    }

    async fn delete_extra(&self, id: &str) -> Result<()> {
        self.drop_extras(extra::Column::Id, id).await
    }

    async fn save(&self, bridge: &Bridge) -> Result<()> {
        let row = entity::ActiveModel {
            server_id: Set(bridge.server_id.clone()),
            machine_id: Set(bridge.machine_id.clone()),
            port: Set(i32::from(bridge.port)),
            transport: Set(bridge.transport.as_str().into()),
            mode: Set(MODE.into()),
            links: Set(i32::from(bridge.links)),
            proxy_protocol: Set(bridge.proxy_protocol),
            create_machine: Set(bridge.create_machine),
            public_host: Set(bridge.public_host.clone()),
            language: Set(bridge.language.code().into()),
            start_seconds: Set(i32::try_from(bridge.start_seconds).unwrap_or_default()),
            entrance: Set(bridge.entrance),
            wakes: Set(bridge.wakes),
            island: Set(bridge.waiting_room.island.as_str().into()),
            waiting_title: Set(bridge.waiting_room.title.clone()),
            waiting_hint: Set(bridge.waiting_room.hint.clone()),
            wakers: Set(bridge.wake_list.wakers.as_str().into()),
            wake_listed: Set(wake_list::written(&bridge.wake_list.listed)),
            wake_whitelist: Set(wake_list::written(&bridge.wake_list.whitelist)),
            updated_at: Set(bridge.updated_at),
        };
        let columns = [
            entity::Column::MachineId,
            entity::Column::Port,
            entity::Column::Transport,
            entity::Column::Mode,
            entity::Column::Links,
            entity::Column::ProxyProtocol,
            entity::Column::PublicHost,
            entity::Column::Language,
            entity::Column::Entrance,
            entity::Column::Wakes,
            entity::Column::UpdatedAt,
        ];
        let upsert = OnConflict::column(entity::Column::ServerId).update_columns(columns).to_owned();
        entity::Entity::insert(row).on_conflict(upsert).exec(&self.db).await.or_internal("cannot save the bridge")?;
        Ok(())
    }

    async fn let_spend(&self, server_id: &str, on: bool) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::CreateMachine, Expr::value(on))
            .filter(entity::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot save the bridge")?;
        Ok(())
    }

    async fn start_took(&self, server_id: &str, seconds: u32) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::StartSeconds, Expr::value(i32::try_from(seconds).unwrap_or_default()))
            .filter(entity::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot record how long the server started")?;
        Ok(())
    }

    async fn furnish(&self, server_id: &str, room: &WaitingRoom) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::Island, Expr::value(room.island.as_str()))
            .col_expr(entity::Column::WaitingTitle, Expr::value(room.title.clone()))
            .col_expr(entity::Column::WaitingHint, Expr::value(room.hint.clone()))
            .filter(entity::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot save the waiting room")?;
        Ok(())
    }

    async fn choose_wakers(&self, server_id: &str, list: &WakeList) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::Wakers, Expr::value(list.wakers.as_str()))
            .col_expr(entity::Column::WakeListed, Expr::value(wake_list::written(&list.listed)))
            .col_expr(entity::Column::WakeWhitelist, Expr::value(wake_list::written(&list.whitelist)))
            .filter(entity::Column::ServerId.eq(server_id))
            .exec(&self.db)
            .await
            .or_internal("cannot save who starts the server")?;
        Ok(())
    }

    async fn keep_whitelist(&self, server_id: &str, whitelist: &[String]) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::WakeWhitelist, Expr::value(wake_list::written(whitelist)))
            .filter(entity::Column::ServerId.eq(server_id))
            .filter(entity::Column::Wakers.eq(Wakers::Whitelist.as_str()))
            .exec(&self.db)
            .await
            .or_internal("cannot save the whitelist")?;
        Ok(())
    }

    async fn delete(&self, server_id: &str) -> Result<()> {
        self.drop_extras(extra::Column::ServerId, server_id).await?;
        entity::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot delete the bridge")?;
        Ok(())
    }

    async fn on_machine(&self, machine_id: &str) -> Result<Vec<Bridge>> {
        let rows = entity::Entity::find()
            .filter(entity::Column::MachineId.eq(machine_id))
            .all(&self.db)
            .await
            .or_internal("cannot list the machine's bridges")?;
        let mut bridges: Vec<Bridge> = rows.into_iter().map(Bridge::from).collect();
        for extra in self.extras(Some((extra::Column::MachineId, machine_id))).await? {
            if let Some(first) = self.get(&extra.server_id).await? {
                bridges.push(extra.beside(&first));
            }
        }
        Ok(bridges)
    }

    async fn all(&self) -> Result<Vec<Bridge>> {
        let rows = entity::Entity::find().all(&self.db).await.or_internal("cannot list bridges")?;
        let mut bridges: Vec<Bridge> = rows.into_iter().map(Bridge::from).collect();
        for extra in self.extras(None).await? {
            let first = bridges.iter().find(|bridge| bridge.extra.is_none() && bridge.server_id == extra.server_id);
            if let Some(bridge) = first.map(|first| extra.clone().beside(first)) {
                bridges.push(bridge);
            }
        }
        Ok(bridges)
    }
}
