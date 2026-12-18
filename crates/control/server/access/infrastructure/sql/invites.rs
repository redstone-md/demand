//! Invites in SQL.

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use super::entity::invite;
use super::rights::RightsColumns;
use crate::access::domain::{Invite, InviteRepository};
use crate::app::ResultExt;

pub struct SqlInvites {
    db: DatabaseConnection,
}

impl SqlInvites {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn one(&self, column: invite::Column, value: &str) -> Result<Option<Invite>> {
        let row = invite::Entity::find()
            .filter(column.eq(value))
            .one(&self.db)
            .await
            .or_internal("cannot read the invite")?;
        Ok(row.map(Invite::from))
    }
}

impl From<invite::Model> for Invite {
    fn from(row: invite::Model) -> Self {
        let columns = RightsColumns {
            preset: row.preset,
            capabilities: row.capabilities,
            scope_all: row.scope_all,
            server_ids: row.server_ids,
        };
        Self {
            id: row.id,
            grantor_id: row.grantor_id,
            invited_by: row.invited_by,
            email: row.email,
            token_hash: row.token_hash,
            rights: columns.into(),
            created_at: row.created_at,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl InviteRepository for SqlInvites {
    async fn insert(&self, stored: &Invite) -> Result<()> {
        let columns = RightsColumns::from(&stored.rights);
        let row = invite::ActiveModel {
            id: Set(stored.id.clone()),
            grantor_id: Set(stored.grantor_id.clone()),
            invited_by: Set(stored.invited_by.clone()),
            email: Set(stored.email.clone()),
            token_hash: Set(stored.token_hash.clone()),
            preset: Set(columns.preset),
            capabilities: Set(columns.capabilities),
            scope_all: Set(columns.scope_all),
            server_ids: Set(columns.server_ids),
            created_at: Set(stored.created_at),
            expires_at: Set(stored.expires_at),
        };
        invite::Entity::insert(row).exec(&self.db).await.or_internal("cannot store the invite")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Invite>> {
        self.one(invite::Column::Id, id).await
    }

    async fn by_token(&self, token_hash: &str) -> Result<Option<Invite>> {
        self.one(invite::Column::TokenHash, token_hash).await
    }

    async fn for_grantor(&self, grantor_id: &str) -> Result<Vec<Invite>> {
        let rows = invite::Entity::find()
            .filter(invite::Column::GrantorId.eq(grantor_id))
            .order_by_desc(invite::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list invites")?;
        Ok(rows.into_iter().map(Invite::from).collect())
    }

    async fn rotate(&self, id: &str, token_hash: &str, expires_at: i64) -> Result<()> {
        invite::Entity::update_many()
            .col_expr(invite::Column::TokenHash, Expr::value(token_hash))
            .col_expr(invite::Column::ExpiresAt, Expr::value(expires_at))
            .filter(invite::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot renew the invite")?;
        Ok(())
    }

    async fn take(&self, token_hash: &str) -> Result<Option<Invite>> {
        let Some(found) = self.by_token(token_hash).await? else { return Ok(None) };
        let deleted = invite::Entity::delete_many()
            .filter(invite::Column::TokenHash.eq(token_hash))
            .exec(&self.db)
            .await
            .or_internal("cannot use the invite")?;
        Ok((deleted.rows_affected == 1).then_some(found))
    }

    async fn delete(&self, id: &str) -> Result<()> {
        invite::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the invite")?;
        Ok(())
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        let either =
            Condition::any().add(invite::Column::GrantorId.eq(user_id)).add(invite::Column::InvitedBy.eq(user_id));
        invite::Entity::delete_many().filter(either).exec(&self.db).await.or_internal("cannot delete invites")?;
        Ok(())
    }
}
