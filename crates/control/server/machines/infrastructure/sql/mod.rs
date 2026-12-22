//! Machines, enrolment tokens and the gateway authority on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;
mod samples;

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::{Error, Result};

use entity::{authority, machine, token};
pub use samples::SqlSamples;

use crate::app::{ResultExt, now};
use crate::machines::domain::{
    AuthorityRepository, EnrolmentToken, Machine, MachineFacts, MachineRepository, StoredAuthority, TokenRepository,
};

/// The machines module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateMachines),
        Box::new(migration::CreateMachineSamples),
        Box::new(migration::AddAutoPlacement),
        Box::new(migration::OfferMachines),
    ]
}

const AUTHORITY_ID: &str = "gateway";

pub struct SqlMachines {
    db: DatabaseConnection,
}

impl SqlMachines {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn facts_json(facts: &MachineFacts) -> String {
    serde_json::to_string(facts).unwrap_or_else(|_| "{}".into())
}

impl From<machine::Model> for Machine {
    fn from(row: machine::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            certificate_sha256: row.certificate_sha256,
            facts: serde_json::from_str(&row.facts).unwrap_or_default(),
            enrolled_at: row.enrolled_at,
            last_seen_at: row.last_seen_at,
            auto_placement: row.auto_placement,
        }
    }
}

#[async_trait]
impl MachineRepository for SqlMachines {
    async fn insert(&self, value: &Machine) -> Result<()> {
        let row = machine::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            name: Set(value.name.clone()),
            certificate_sha256: Set(value.certificate_sha256.clone()),
            facts: Set(facts_json(&value.facts)),
            enrolled_at: Set(value.enrolled_at),
            last_seen_at: Set(value.last_seen_at),
            auto_placement: Set(value.auto_placement),
        };
        machine::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the machine")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Machine>> {
        let row = machine::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the machine")?;
        Ok(row.map(Machine::from))
    }

    async fn by_certificate(&self, sha256: &str) -> Result<Option<Machine>> {
        let row = machine::Entity::find()
            .filter(machine::Column::CertificateSha256.eq(sha256))
            .one(&self.db)
            .await
            .or_internal("cannot load the machine")?;
        Ok(row.map(Machine::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<Machine>> {
        let rows = machine::Entity::find()
            .filter(machine::Column::OwnerId.eq(owner_id))
            .order_by_asc(machine::Column::Name)
            .order_by_asc(machine::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list machines")?;
        Ok(rows.into_iter().map(Machine::from).collect())
    }

    async fn seen(&self, id: &str, facts: Option<&MachineFacts>, at: i64) -> Result<()> {
        let mut update = machine::Entity::update_many()
            .filter(machine::Column::Id.eq(id))
            .col_expr(machine::Column::LastSeenAt, Expr::value(Some(at)));
        if let Some(facts) = facts {
            update = update.col_expr(machine::Column::Facts, Expr::value(facts_json(facts)));
        }
        update.exec(&self.db).await.or_internal("cannot save the machine")?;
        Ok(())
    }

    async fn set_auto_placement(&self, id: &str, on: bool) -> Result<()> {
        let result = machine::Entity::update_many()
            .filter(machine::Column::Id.eq(id))
            .col_expr(machine::Column::AutoPlacement, Expr::value(on))
            .exec(&self.db)
            .await
            .or_internal("cannot save the machine")?;
        if result.rows_affected == 0 {
            return Err(Error::not_found());
        }
        Ok(())
    }

    async fn hand_over(&self, from: &str, to: &str) -> Result<()> {
        machine::Entity::update_many()
            .filter(machine::Column::OwnerId.eq(from))
            .col_expr(machine::Column::OwnerId, Expr::value(to))
            .exec(&self.db)
            .await
            .or_internal("cannot hand the machines over")?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        machine::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the machine")?;
        Ok(())
    }
}

pub struct SqlTokens {
    db: DatabaseConnection,
}

impl SqlTokens {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<token::Model> for EnrolmentToken {
    fn from(row: token::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            secret_sha256: row.secret_sha256,
            created_at: row.created_at,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl TokenRepository for SqlTokens {
    async fn insert(&self, value: &EnrolmentToken) -> Result<()> {
        // Expired tokens are useless; clearing them here keeps the table small without a sweeper.
        token::Entity::delete_many()
            .filter(token::Column::ExpiresAt.lte(now()))
            .exec(&self.db)
            .await
            .or_internal("cannot clear expired tokens")?;
        let row = token::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            name: Set(value.name.clone()),
            secret_sha256: Set(value.secret_sha256.clone()),
            created_at: Set(value.created_at),
            expires_at: Set(value.expires_at),
        };
        token::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the token")?;
        Ok(())
    }

    async fn pending(&self, owner_id: &str, now: i64) -> Result<Vec<EnrolmentToken>> {
        let rows = token::Entity::find()
            .filter(token::Column::OwnerId.eq(owner_id))
            .filter(token::Column::ExpiresAt.gt(now))
            .order_by_desc(token::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list tokens")?;
        Ok(rows.into_iter().map(EnrolmentToken::from).collect())
    }

    async fn get(&self, id: &str) -> Result<Option<EnrolmentToken>> {
        let row = token::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the token")?;
        Ok(row.map(EnrolmentToken::from))
    }

    async fn take(&self, secret_sha256: &str, now: i64) -> Result<Option<EnrolmentToken>> {
        let Some(row) = token::Entity::find()
            .filter(token::Column::SecretSha256.eq(secret_sha256))
            .filter(token::Column::ExpiresAt.gt(now))
            .one(&self.db)
            .await
            .or_internal("cannot load the token")?
        else {
            return Ok(None);
        };
        // Only the request that deletes the row may use it.
        let deleted =
            token::Entity::delete_by_id(row.id.clone()).exec(&self.db).await.or_internal("cannot spend the token")?;
        Ok((deleted.rows_affected == 1).then(|| row.into()))
    }

    async fn hand_over(&self, from: &str, to: &str) -> Result<()> {
        token::Entity::update_many()
            .filter(token::Column::OwnerId.eq(from))
            .col_expr(token::Column::OwnerId, Expr::value(to))
            .exec(&self.db)
            .await
            .or_internal("cannot hand the tokens over")?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        token::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the token")?;
        Ok(())
    }
}

pub struct SqlAuthority {
    db: DatabaseConnection,
}

impl SqlAuthority {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl AuthorityRepository for SqlAuthority {
    async fn load(&self) -> Result<Option<StoredAuthority>> {
        let row = authority::Entity::find_by_id(AUTHORITY_ID)
            .one(&self.db)
            .await
            .or_internal("cannot load the gateway authority")?;
        Ok(row.map(|row| StoredAuthority { certificate_pem: row.certificate_pem, key_pem: row.key_pem }))
    }

    async fn init(&self, value: &StoredAuthority) -> Result<StoredAuthority> {
        let row = authority::ActiveModel {
            id: Set(AUTHORITY_ID.into()),
            certificate_pem: Set(value.certificate_pem.clone()),
            key_pem: Set(value.key_pem.clone()),
            created_at: Set(now()),
        };
        // Two instances starting together on one database must end up with the same authority.
        authority::Entity::insert(row)
            .on_conflict_do_nothing_on([authority::Column::Id])
            .exec(&self.db)
            .await
            .or_internal("cannot save the gateway authority")?;
        self.load().await?.ok_or_else(|| Error::internal("the gateway authority was not saved"))
    }
}
