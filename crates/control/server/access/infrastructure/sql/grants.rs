//! Grants in SQL.

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::{Error, Result};

use super::entity::grant;
use super::rights::RightsColumns;
use crate::access::domain::{ALREADY_MEMBER, Grant, GrantRepository, Rights};
use crate::app::ResultExt;

pub struct SqlGrants {
    db: DatabaseConnection,
}

impl SqlGrants {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn rows(&self, condition: Condition) -> Result<Vec<Grant>> {
        let rows = grant::Entity::find()
            .filter(condition)
            .order_by_asc(grant::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list grants")?;
        Ok(rows.into_iter().map(Grant::from).collect())
    }
}

impl From<grant::Model> for Grant {
    fn from(row: grant::Model) -> Self {
        let columns = RightsColumns {
            preset: row.preset,
            capabilities: row.capabilities,
            scope_all: row.scope_all,
            server_ids: row.server_ids,
        };
        Self {
            id: row.id,
            grantor_id: row.grantor_id,
            grantee_id: row.grantee_id,
            invited_by: row.invited_by,
            rights: columns.into(),
            created_at: row.created_at,
            updated_at: row.updated_at,
            last_seen_at: row.last_seen_at,
        }
    }
}

#[async_trait]
impl GrantRepository for SqlGrants {
    async fn insert(&self, stored: &Grant) -> Result<()> {
        let existing = grant::Entity::find()
            .filter(grant::Column::GrantorId.eq(&stored.grantor_id))
            .filter(grant::Column::GranteeId.eq(&stored.grantee_id))
            .one(&self.db)
            .await
            .or_internal("cannot read the grant")?;
        if existing.is_some() {
            return Err(Error::conflict(ALREADY_MEMBER));
        }
        let columns = RightsColumns::from(&stored.rights);
        let row = grant::ActiveModel {
            id: Set(stored.id.clone()),
            grantor_id: Set(stored.grantor_id.clone()),
            grantee_id: Set(stored.grantee_id.clone()),
            invited_by: Set(stored.invited_by.clone()),
            preset: Set(columns.preset),
            capabilities: Set(columns.capabilities),
            scope_all: Set(columns.scope_all),
            server_ids: Set(columns.server_ids),
            created_at: Set(stored.created_at),
            updated_at: Set(stored.updated_at),
            last_seen_at: Set(stored.last_seen_at),
        };
        // The unique index catches a second accept racing this one.
        grant::Entity::insert(row).exec(&self.db).await.map_err(|_| Error::conflict(ALREADY_MEMBER))?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Grant>> {
        let row = grant::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot read the grant")?;
        Ok(row.map(Grant::from))
    }

    async fn for_grantee(&self, grantee_id: &str) -> Result<Vec<Grant>> {
        self.rows(Condition::all().add(grant::Column::GranteeId.eq(grantee_id))).await
    }

    async fn all(&self) -> Result<Vec<Grant>> {
        self.rows(Condition::all()).await
    }

    async fn set_rights(&self, id: &str, rights: &Rights, at: i64) -> Result<()> {
        let columns = RightsColumns::from(rights);
        grant::Entity::update_many()
            .col_expr(grant::Column::Preset, Expr::value(columns.preset))
            .col_expr(grant::Column::Capabilities, Expr::value(columns.capabilities))
            .col_expr(grant::Column::ScopeAll, Expr::value(columns.scope_all))
            .col_expr(grant::Column::ServerIds, Expr::value(columns.server_ids))
            .col_expr(grant::Column::UpdatedAt, Expr::value(at))
            .filter(grant::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot update the grant")?;
        Ok(())
    }

    async fn touch(&self, ids: &[String], at: i64) -> Result<()> {
        grant::Entity::update_many()
            .col_expr(grant::Column::LastSeenAt, Expr::value(at))
            .filter(grant::Column::Id.is_in(ids.iter().cloned()))
            .exec(&self.db)
            .await
            .or_internal("cannot record the visit")?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<()> {
        grant::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the grant")?;
        Ok(())
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        let either =
            Condition::any().add(grant::Column::GrantorId.eq(user_id)).add(grant::Column::GranteeId.eq(user_id));
        grant::Entity::delete_many().filter(either).exec(&self.db).await.or_internal("cannot delete grants")?;
        Ok(())
    }
}
