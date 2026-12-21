//! Cloud accounts and cloud machines on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;
mod spend;

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
};
use voltrs::Result;

use entity::{account, machine};
pub use spend::{SqlBudgets, SqlUsage};

use crate::app::ResultExt;
use crate::clouds::domain::{
    AccountRepository, CloudAccount, CloudMachine, CloudMachineRepository, CloudProvider, Market,
};

/// The clouds module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateClouds), Box::new(migration::CreateSpend), Box::new(migration::AddMarket)]
}

pub struct SqlAccounts {
    db: DatabaseConnection,
}

impl SqlAccounts {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<account::Model> for CloudAccount {
    fn from(row: account::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            // Only known providers are ever stored.
            provider: CloudProvider::parse(&row.provider).unwrap_or(CloudProvider::Aws),
            name: row.name,
            region: row.region,
            key_id: row.key_id,
            sealed_secret: row.sealed_secret,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl AccountRepository for SqlAccounts {
    async fn insert(&self, value: &CloudAccount) -> Result<()> {
        let row = account::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            provider: Set(value.provider.as_str().to_owned()),
            name: Set(value.name.clone()),
            region: Set(value.region.clone()),
            key_id: Set(value.key_id.clone()),
            sealed_secret: Set(value.sealed_secret.clone()),
            created_at: Set(value.created_at),
        };
        account::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the cloud account")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<CloudAccount>> {
        let row = account::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the cloud account")?;
        Ok(row.map(CloudAccount::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<CloudAccount>> {
        let rows = account::Entity::find()
            .filter(account::Column::OwnerId.eq(owner_id))
            .order_by_asc(account::Column::Name)
            .order_by_asc(account::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list cloud accounts")?;
        Ok(rows.into_iter().map(CloudAccount::from).collect())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        account::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the cloud account")?;
        Ok(())
    }
}

pub struct SqlCloudMachines {
    db: DatabaseConnection,
}

impl SqlCloudMachines {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<machine::Model> for CloudMachine {
    fn from(row: machine::Model) -> Self {
        Self {
            machine_id: row.machine_id,
            owner_id: row.owner_id,
            account_id: row.account_id,
            name: row.name,
            instance_id: row.instance_id,
            machine_type: row.machine_type,
            disk_gb: u32::try_from(row.disk_gb).unwrap_or_default(),
            market: Market::parse(&row.market),
            zone: row.zone,
            interrupted_at: row.interrupted_at,
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl CloudMachineRepository for SqlCloudMachines {
    async fn insert(&self, value: &CloudMachine) -> Result<()> {
        let row = machine::ActiveModel {
            machine_id: Set(value.machine_id.clone()),
            owner_id: Set(value.owner_id.clone()),
            account_id: Set(value.account_id.clone()),
            name: Set(value.name.clone()),
            instance_id: Set(value.instance_id.clone()),
            machine_type: Set(value.machine_type.clone()),
            disk_gb: Set(i32::try_from(value.disk_gb).unwrap_or(i32::MAX)),
            market: Set(value.market.as_str().to_owned()),
            zone: Set(value.zone.clone()),
            interrupted_at: Set(value.interrupted_at),
            created_at: Set(value.created_at),
        };
        machine::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the cloud machine")?;
        Ok(())
    }

    async fn get(&self, machine_id: &str) -> Result<Option<CloudMachine>> {
        let row =
            machine::Entity::find_by_id(machine_id).one(&self.db).await.or_internal("cannot load the cloud machine")?;
        Ok(row.map(CloudMachine::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<CloudMachine>> {
        let rows = machine::Entity::find()
            .filter(machine::Column::OwnerId.eq(owner_id))
            .order_by_desc(machine::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list cloud machines")?;
        Ok(rows.into_iter().map(CloudMachine::from).collect())
    }

    async fn count_in(&self, account_id: &str) -> Result<u64> {
        machine::Entity::find()
            .filter(machine::Column::AccountId.eq(account_id))
            .count(&self.db)
            .await
            .or_internal("cannot count cloud machines")
    }

    async fn set_interrupted(&self, machine_id: &str, at: Option<i64>) -> Result<()> {
        machine::Entity::update_many()
            .filter(machine::Column::MachineId.eq(machine_id))
            .col_expr(machine::Column::InterruptedAt, Expr::value(at))
            .exec(&self.db)
            .await
            .or_internal("cannot save the cloud machine")?;
        Ok(())
    }

    async fn delete(&self, machine_id: &str) -> Result<()> {
        machine::Entity::delete_by_id(machine_id)
            .exec(&self.db)
            .await
            .or_internal("cannot delete the cloud machine")?;
        Ok(())
    }
}
