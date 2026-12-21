//! Usage spans and budgets on SQLite, PostgreSQL and MySQL.

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::Result;

use super::entity::{budget, usage};
use crate::app::ResultExt;
use crate::clouds::domain::{Budget, BudgetRepository, Usage, UsageKind, UsageRepository};

pub struct SqlUsage {
    db: DatabaseConnection,
}

impl SqlUsage {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<usage::Model> for Usage {
    fn from(row: usage::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            account_id: row.account_id,
            machine_id: row.machine_id,
            kind: UsageKind::parse(&row.kind),
            usd_per_hour: row.usd_per_hour,
            started_at: row.started_at,
            ended_at: row.ended_at,
        }
    }
}

/// Open spans of a machine, of one kind or of every kind.
fn open_spans(machine_id: &str, kind: Option<UsageKind>) -> Condition {
    let condition = Condition::all().add(usage::Column::MachineId.eq(machine_id)).add(usage::Column::EndedAt.is_null());
    match kind {
        Some(kind) => condition.add(usage::Column::Kind.eq(kind.as_str())),
        None => condition,
    }
}

#[async_trait]
impl UsageRepository for SqlUsage {
    async fn open(&self, value: &Usage) -> Result<()> {
        let row = usage::ActiveModel {
            id: Set(value.id.clone()),
            owner_id: Set(value.owner_id.clone()),
            account_id: Set(value.account_id.clone()),
            machine_id: Set(value.machine_id.clone()),
            kind: Set(value.kind.as_str().to_owned()),
            usd_per_hour: Set(value.usd_per_hour),
            started_at: Set(value.started_at),
            ended_at: Set(value.ended_at),
        };
        usage::Entity::insert(row).exec(&self.db).await.or_internal("cannot save cloud usage")?;
        Ok(())
    }

    async fn close(&self, machine_id: &str, kind: Option<UsageKind>, at: i64) -> Result<()> {
        usage::Entity::update_many()
            .filter(open_spans(machine_id, kind))
            .col_expr(usage::Column::EndedAt, Expr::value(Some(at)))
            .exec(&self.db)
            .await
            .or_internal("cannot save cloud usage")?;
        Ok(())
    }

    async fn open_rate(&self, machine_id: &str, kind: UsageKind) -> Result<Option<f64>> {
        let open = usage::Entity::find()
            .filter(open_spans(machine_id, Some(kind)))
            .one(&self.db)
            .await
            .or_internal("cannot load cloud usage")?;
        Ok(open.map(|span| span.usd_per_hour))
    }

    async fn since(&self, owner_id: &str, since: i64) -> Result<Vec<Usage>> {
        let billed = Condition::any().add(usage::Column::EndedAt.is_null()).add(usage::Column::EndedAt.gt(since));
        let rows = usage::Entity::find()
            .filter(usage::Column::OwnerId.eq(owner_id))
            .filter(billed)
            .all(&self.db)
            .await
            .or_internal("cannot load cloud usage")?;
        Ok(rows.into_iter().map(Usage::from).collect())
    }
}

pub struct SqlBudgets {
    db: DatabaseConnection,
}

impl SqlBudgets {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl BudgetRepository for SqlBudgets {
    async fn put(&self, value: &Budget) -> Result<()> {
        let row = budget::ActiveModel {
            account_id: Set(value.account_id.clone()),
            owner_id: Set(value.owner_id.clone()),
            credits_usd: Set(value.credits_usd),
            expires_at: Set(value.expires_at),
            set_at: Set(value.set_at),
        };
        let mut upsert = OnConflict::column(budget::Column::AccountId);
        upsert.update_columns([budget::Column::CreditsUsd, budget::Column::ExpiresAt, budget::Column::SetAt]);
        budget::Entity::insert(row).on_conflict(upsert).exec(&self.db).await.or_internal("cannot save the budget")?;
        Ok(())
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<Budget>> {
        let rows = budget::Entity::find()
            .filter(budget::Column::OwnerId.eq(owner_id))
            .all(&self.db)
            .await
            .or_internal("cannot load budgets")?;
        Ok(rows
            .into_iter()
            .map(|row| Budget {
                account_id: row.account_id,
                owner_id: row.owner_id,
                credits_usd: row.credits_usd,
                expires_at: row.expires_at,
                set_at: row.set_at,
            })
            .collect())
    }

    async fn delete(&self, account_id: &str) -> Result<()> {
        budget::Entity::delete_by_id(account_id).exec(&self.db).await.or_internal("cannot delete the budget")?;
        Ok(())
    }
}
