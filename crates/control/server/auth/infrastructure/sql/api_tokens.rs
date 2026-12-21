//! Personal API tokens in SQL.

use async_trait::async_trait;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::Result;

use super::entities::api_token;
use crate::app::ResultExt;
use crate::auth::domain::{ApiToken, ApiTokenRepository};

pub struct SqlApiTokens {
    db: DatabaseConnection,
}

impl SqlApiTokens {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<api_token::Model> for ApiToken {
    fn from(row: api_token::Model) -> Self {
        Self {
            id: row.id,
            user_id: row.user_id,
            name: row.name,
            hint: row.hint,
            created_at: row.created_at,
            last_used_at: row.last_used_at,
        }
    }
}

#[async_trait]
impl ApiTokenRepository for SqlApiTokens {
    async fn create(&self, token: &ApiToken, hash: &str) -> Result<()> {
        let row = api_token::ActiveModel {
            id: Set(token.id.clone()),
            hash: Set(hash.to_owned()),
            user_id: Set(token.user_id.clone()),
            name: Set(token.name.clone()),
            hint: Set(token.hint.clone()),
            created_at: Set(token.created_at),
            last_used_at: Set(token.last_used_at),
        };
        api_token::Entity::insert(row).exec(&self.db).await.or_internal("cannot store the API token")?;
        Ok(())
    }

    async fn by_hash(&self, hash: &str) -> Result<Option<ApiToken>> {
        let row = api_token::Entity::find()
            .filter(api_token::Column::Hash.eq(hash))
            .one(&self.db)
            .await
            .or_internal("cannot load the API token")?;
        Ok(row.map(ApiToken::from))
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<ApiToken>> {
        let rows = api_token::Entity::find()
            .filter(api_token::Column::UserId.eq(user_id))
            .order_by_desc(api_token::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list API tokens")?;
        Ok(rows.into_iter().map(ApiToken::from).collect())
    }

    async fn touch(&self, id: &str, at: i64) -> Result<()> {
        api_token::Entity::update_many()
            .col_expr(api_token::Column::LastUsedAt, sea_orm::sea_query::Expr::value(at))
            .filter(api_token::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot record the API token's use")?;
        Ok(())
    }

    async fn delete(&self, user_id: &str, id: &str) -> Result<()> {
        api_token::Entity::delete_many()
            .filter(api_token::Column::Id.eq(id))
            .filter(api_token::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot revoke the API token")?;
        Ok(())
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        api_token::Entity::delete_many()
            .filter(api_token::Column::UserId.eq(user_id))
            .exec(&self.db)
            .await
            .or_internal("cannot delete API tokens")?;
        Ok(())
    }
}
