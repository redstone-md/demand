//! DNS zones and server domains on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::SqlErr;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::{Error, Result};

use entity::{server_domain, zone};

use crate::app::ResultExt;
use crate::domains::domain::{
    DnsProviderKind, DnsZone, DomainStatus, ServerDomain, ServerDomainRepository, ZoneRepository,
};

/// The domains module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateDomains), Box::new(migration::SeveralNames)]
}

pub struct SqlZones {
    db: DatabaseConnection,
}

impl SqlZones {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<zone::Model> for DnsZone {
    fn from(row: zone::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            // Only known providers are ever stored.
            provider: DnsProviderKind::parse(&row.provider).unwrap_or(DnsProviderKind::Cloudflare),
            name: row.name,
            zone_id: row.zone_id,
            sealed_token: row.sealed_token,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl ZoneRepository for SqlZones {
    async fn insert(&self, value: &DnsZone) -> Result<()> {
        let row = zone::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            provider: Set(value.provider.as_str().to_owned()),
            name: Set(value.name.clone()),
            zone_id: Set(value.zone_id.clone()),
            sealed_token: Set(value.sealed_token.clone()),
            created_at: Set(value.created_at),
        };
        zone::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the zone")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<DnsZone>> {
        let row = zone::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the zone")?;
        Ok(row.map(DnsZone::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<DnsZone>> {
        let rows = zone::Entity::find()
            .filter(zone::Column::OwnerId.eq(owner_id))
            .order_by_asc(zone::Column::Name)
            .order_by_asc(zone::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list zones")?;
        Ok(rows.into_iter().map(DnsZone::from).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        zone::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the zone")?;
        Ok(())
    }

    async fn set_token(&self, id: &str, sealed_token: &str) -> Result<()> {
        let row = zone::ActiveModel {
            id: Set(id.to_owned()),
            sealed_token: Set(sealed_token.to_owned()),
            ..Default::default()
        };
        zone::Entity::update(row).exec(&self.db).await.or_internal("cannot update the zone")?;
        Ok(())
    }
}

pub struct SqlServerDomains {
    db: DatabaseConnection,
}

impl SqlServerDomains {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn rows(&self, filter: Option<(server_domain::Column, &str)>) -> Result<Vec<ServerDomain>> {
        let mut query = server_domain::Entity::find();
        if let Some((column, value)) = filter {
            query = query.filter(column.eq(value));
        }
        let rows = query
            .order_by_asc(server_domain::Column::ServerId)
            // Ids are made in order of time, the server's own before any other.
            .order_by_asc(server_domain::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list server domains")?;
        Ok(rows.into_iter().map(ServerDomain::from).collect())
    }
}

impl From<server_domain::Model> for ServerDomain {
    fn from(row: server_domain::Model) -> Self {
        Self {
            id: row.id,
            server_id: row.server_id,
            leads_to: row.leads_to,
            zone_id: row.zone_id,
            name: row.name,
            record_ids: serde_json::from_str(&row.record_ids).unwrap_or_default(),
            applied_address: row.applied_address,
            status: DomainStatus::parse(&row.status),
            message: row.message,
            retired: serde_json::from_str(&row.retired).unwrap_or_default(),
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl ServerDomainRepository for SqlServerDomains {
    async fn of_server(&self, server_id: &str) -> Result<Vec<ServerDomain>> {
        self.rows(Some((server_domain::Column::ServerId, server_id))).await
    }

    async fn get(&self, id: &str) -> Result<Option<ServerDomain>> {
        let row =
            server_domain::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the server domain")?;
        Ok(row.map(ServerDomain::from))
    }

    async fn save(&self, value: &ServerDomain) -> Result<()> {
        let row = server_domain::ActiveModel {
            id: Set(value.id.clone()),
            server_id: Set(value.server_id.clone()),
            leads_to: Set(value.leads_to.clone()),
            zone_id: Set(value.zone_id.clone()),
            name: Set(value.name.clone()),
            record_ids: Set(serde_json::to_string(&value.record_ids).or_internal("cannot encode record ids")?),
            applied_address: Set(value.applied_address.clone()),
            status: Set(value.status.as_str().to_owned()),
            message: Set(value.message.clone()),
            retired: Set(serde_json::to_string(&value.retired).or_internal("cannot encode retired names")?),
            updated_at: Set(value.updated_at),
        };
        // Not an upsert: MySQL's form would update the row of another server holding the same name.
        let exists = server_domain::Entity::find_by_id(&value.id)
            .one(&self.db)
            .await
            .or_internal("cannot load the server domain")?;
        let saved = match exists {
            Some(_) => server_domain::Entity::update(row).exec(&self.db).await.map(drop),
            None => server_domain::Entity::insert(row).exec(&self.db).await.map(drop),
        };
        match saved {
            Ok(()) => Ok(()),
            Err(error) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Err(Error::validation([("name", "Another server already uses this name.".to_owned())]))
            }
            Err(error) => Err(error).or_internal("cannot save the server domain"),
        }
    }

    async fn delete(&self, id: &str) -> Result<()> {
        server_domain::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the server domain")?;
        Ok(())
    }

    async fn all(&self) -> Result<Vec<ServerDomain>> {
        self.rows(None).await
    }

    async fn using(&self, zone_id: &str) -> Result<Vec<ServerDomain>> {
        self.rows(Some((server_domain::Column::ZoneId, zone_id))).await
    }

    async fn by_name(&self, zone_id: &str, name: &str) -> Result<Option<ServerDomain>> {
        let row = server_domain::Entity::find()
            .filter(server_domain::Column::ZoneId.eq(zone_id))
            .filter(server_domain::Column::Name.eq(name))
            .one(&self.db)
            .await
            .or_internal("cannot load the server domain")?;
        Ok(row.map(ServerDomain::from))
    }
}
