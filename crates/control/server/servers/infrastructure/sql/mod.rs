//! Servers on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use voltrs::{Error, Result};

use crate::app::ResultExt;
use crate::servers::domain::{
    IdlePolicy, Server, ServerFilter, ServerPage, ServerRepository, ServerState, SettingsPart,
};

/// The servers module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateServers),
        Box::new(migration::AddPlacement),
        Box::new(migration::AddAutoPlacement),
        Box::new(migration::AddIdleAfter),
        Box::new(migration::AddIdlePolicy),
        Box::new(migration::AddEula),
        Box::new(migration::AddAutoSpot),
        Box::new(migration::AddAutoRestart),
        Box::new(migration::AddAutoCloud),
        Box::new(migration::AddOwnPorts),
    ]
}

fn memory(server: &Server) -> i32 {
    i32::try_from(server.memory_mb).unwrap_or(i32::MAX)
}

fn idle_after(server: &Server) -> i32 {
    i32::try_from(server.idle_after).unwrap_or(i32::MAX)
}

fn idle_policy(server: &Server) -> String {
    server.idle_policy.map(|policy| policy.as_str().to_owned()).unwrap_or_default()
}

fn own_ports(server: &Server) -> String {
    serde_json::to_string(&server.own_ports).unwrap_or_default()
}

fn variables(server: &Server) -> String {
    serde_json::to_string(&server.variables).unwrap_or_else(|_| "[]".into())
}

pub struct SqlServers {
    db: DatabaseConnection,
}

impl SqlServers {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<entity::Model> for Server {
    fn from(row: entity::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            egg_id: row.egg_id,
            egg_name: row.egg_name,
            image: row.image,
            memory_mb: u32::try_from(row.memory_mb).unwrap_or_default(),
            machine_id: row.machine_id,
            port: u16::try_from(row.port).unwrap_or_default(),
            auto_placed: row.auto_placed,
            auto_spot: row.auto_spot,
            auto_cloud: row.auto_cloud,
            idle_after: u32::try_from(row.idle_after).unwrap_or_default(),
            idle_policy: IdlePolicy::parse(&row.idle_policy),
            restore_pending: row.restore_pending,
            eula_accepted: row.eula_accepted,
            auto_restart: row.auto_restart,
            variables: serde_json::from_str(&row.variables).unwrap_or_default(),
            own_ports: row.own_ports.and_then(|ports| serde_json::from_str(&ports).ok()).unwrap_or_default(),
            state: ServerState::parse(&row.state),
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ServerRepository for SqlServers {
    async fn insert(&self, server: &Server) -> Result<()> {
        let row = entity::ActiveModel {
            id: Set(server.id.clone()),
            owner_id: Set(server.owner_id.clone()),
            name: Set(server.name.clone()),
            egg_id: Set(server.egg_id.clone()),
            egg_name: Set(server.egg_name.clone()),
            image: Set(server.image.clone()),
            memory_mb: Set(memory(server)),
            machine_id: Set(server.machine_id.clone()),
            port: Set(i32::from(server.port)),
            auto_placed: Set(server.auto_placed),
            auto_spot: Set(server.auto_spot),
            auto_cloud: Set(server.auto_cloud),
            idle_after: Set(idle_after(server)),
            idle_policy: Set(idle_policy(server)),
            restore_pending: Set(server.restore_pending),
            eula_accepted: Set(server.eula_accepted),
            auto_restart: Set(server.auto_restart),
            variables: Set(variables(server)),
            own_ports: Set(Some(own_ports(server))),
            state: Set(server.state.as_str().into()),
            created_at: Set(server.created_at),
            updated_at: Set(server.updated_at),
        };
        entity::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the server")?;
        Ok(())
    }

    async fn update(&self, server: &Server, part: SettingsPart) -> Result<()> {
        let mut update = entity::Entity::update_many()
            .filter(entity::Column::Id.eq(server.id.as_str()))
            .col_expr(entity::Column::EggName, Expr::value(server.egg_name.clone()))
            .col_expr(entity::Column::UpdatedAt, Expr::value(server.updated_at));
        update = match part {
            SettingsPart::General => update
                .col_expr(entity::Column::Name, Expr::value(server.name.clone()))
                .col_expr(entity::Column::Image, Expr::value(server.image.clone()))
                .col_expr(entity::Column::MemoryMb, Expr::value(memory(server)))
                .col_expr(entity::Column::MachineId, Expr::value(server.machine_id.clone()))
                .col_expr(entity::Column::Port, Expr::value(i32::from(server.port)))
                .col_expr(entity::Column::AutoPlaced, Expr::value(server.auto_placed))
                .col_expr(entity::Column::AutoSpot, Expr::value(server.auto_spot))
                .col_expr(entity::Column::AutoCloud, Expr::value(server.auto_cloud))
                .col_expr(entity::Column::IdleAfter, Expr::value(idle_after(server)))
                .col_expr(entity::Column::IdlePolicy, Expr::value(idle_policy(server)))
                .col_expr(entity::Column::RestorePending, Expr::value(server.restore_pending))
                .col_expr(entity::Column::EulaAccepted, Expr::value(server.eula_accepted))
                .col_expr(entity::Column::AutoRestart, Expr::value(server.auto_restart)),
            SettingsPart::Variables => update.col_expr(entity::Column::Variables, Expr::value(variables(server))),
            SettingsPart::Ports => update.col_expr(entity::Column::OwnPorts, Expr::value(own_ports(server))),
            SettingsPart::Software => update
                .col_expr(entity::Column::EggId, Expr::value(server.egg_id.clone()))
                .col_expr(entity::Column::Image, Expr::value(server.image.clone()))
                .col_expr(entity::Column::MemoryMb, Expr::value(memory(server)))
                .col_expr(entity::Column::Variables, Expr::value(variables(server))),
        };
        let result = update.exec(&self.db).await.or_internal("cannot save the server")?;
        if result.rows_affected == 0 {
            return Err(Error::not_found());
        }
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Server>> {
        let row = entity::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the server")?;
        Ok(row.map(Server::from))
    }

    async fn list(&self, filters: &[ServerFilter], offset: u64, limit: u64) -> Result<ServerPage> {
        if filters.is_empty() {
            return Ok(ServerPage { servers: Vec::new(), total: 0 });
        }
        let mut any = Condition::any();
        for filter in filters {
            let owner = filter.owner_id.as_deref().map(|id| entity::Column::OwnerId.eq(id));
            let mut owned = Condition::all().add_option(owner);
            if let Some(ids) = &filter.ids {
                owned = owned.add(entity::Column::Id.is_in(ids.iter().cloned()));
            }
            any = any.add(owned);
        }
        let select = entity::Entity::find().filter(any);
        let total = select.clone().count(&self.db).await.or_internal("cannot count servers")?;
        let rows = select
            .order_by_desc(entity::Column::CreatedAt)
            .order_by_desc(entity::Column::Id)
            .offset(offset)
            .limit(limit)
            .all(&self.db)
            .await
            .or_internal("cannot list servers")?;
        Ok(ServerPage { servers: rows.into_iter().map(Server::from).collect(), total })
    }

    async fn count_on(&self, machine_id: &str) -> Result<u64> {
        entity::Entity::find()
            .filter(entity::Column::MachineId.eq(machine_id))
            .count(&self.db)
            .await
            .or_internal("cannot count the machine's servers")
    }

    async fn on_machine(&self, machine_id: &str) -> Result<Vec<Server>> {
        let rows = entity::Entity::find()
            .filter(entity::Column::MachineId.eq(machine_id))
            .order_by_asc(entity::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list the machine's servers")?;
        Ok(rows.into_iter().map(Server::from).collect())
    }

    async fn restore_pending(&self) -> Result<Vec<Server>> {
        let rows = entity::Entity::find()
            .filter(entity::Column::RestorePending.eq(true))
            .all(&self.db)
            .await
            .or_internal("cannot list the servers awaiting a restore")?;
        Ok(rows.into_iter().map(Server::from).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        entity::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the server")?;
        Ok(())
    }
}
