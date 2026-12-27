use async_trait::async_trait;
use sea_orm::sea_query::{Expr, Query};
use sea_orm::{ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder};
use voltrs::{Error, Result, serde_json};

use super::entities::{client, grant};
use crate::app::ResultExt;
use crate::connections::domain::{Client, ConnectionRepository, Grant, IssuedTokens, Scope};

pub struct SqlConnections {
    db: DatabaseConnection,
}

impl SqlConnections {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn find(&self, condition: Condition) -> Result<Option<Grant>> {
        let row = grant::Entity::find().filter(condition).one(&self.db).await.or_internal("cannot read the app")?;
        row.map(read).transpose()
    }

    async fn remove(&self, condition: Condition) -> Result<()> {
        grant::Entity::delete_many().filter(condition).exec(&self.db).await.or_internal("cannot disconnect the app")?;
        Ok(())
    }
}

fn read(row: grant::Model) -> Result<Grant> {
    let tokens = match (row.access_hash, row.refresh_hash) {
        (Some(access_hash), Some(refresh_hash)) => Some(IssuedTokens {
            access_hash,
            access_expires_at: row.access_expires_at.unwrap_or_default(),
            refresh_hash,
            refresh_expires_at: row.refresh_expires_at.unwrap_or_default(),
            family_hash: row.family_hash.unwrap_or_default(),
            replaced_hash: row.replaced_hash,
            issued_at: row.issued_at.unwrap_or_default(),
        }),
        _ => None,
    };
    Ok(Grant {
        id: row.id,
        user_id: row.user_id,
        client_id: row.client_id,
        client_name: row.client_name,
        scope: Scope::parse(&row.scope).ok_or_else(|| Error::internal("a stored app names an unknown access"))?,
        redirect_uri: row.redirect_uri,
        code_hash: row.code_hash,
        code_challenge: row.code_challenge,
        code_expires_at: row.code_expires_at,
        tokens,
        created_at: row.created_at,
        last_used_at: row.last_used_at,
    })
}

#[async_trait]
impl ConnectionRepository for SqlConnections {
    async fn add_client(&self, client: &Client) -> Result<()> {
        let row = client::ActiveModel {
            id: Set(client.id.clone()),
            name: Set(client.name.clone()),
            redirect_uris: Set(serde_json::to_string(&client.redirect_uris)?),
            created_at: Set(client.created_at),
        };
        client::Entity::insert(row).exec(&self.db).await.or_internal("cannot register the app")?;
        Ok(())
    }

    async fn client(&self, id: &str) -> Result<Option<Client>> {
        let row = client::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot read the app")?;
        row.map(|row| {
            Ok(Client {
                redirect_uris: serde_json::from_str(&row.redirect_uris)?,
                id: row.id,
                name: row.name,
                created_at: row.created_at,
            })
        })
        .transpose()
    }

    /// Writes the approval only; its tokens come with `set_tokens`.
    async fn add_grant(&self, grant: &Grant) -> Result<()> {
        let row = grant::ActiveModel {
            id: Set(grant.id.clone()),
            user_id: Set(grant.user_id.clone()),
            client_id: Set(grant.client_id.clone()),
            client_name: Set(grant.client_name.clone()),
            scope: Set(grant.scope.as_str().into()),
            redirect_uri: Set(grant.redirect_uri.clone()),
            code_hash: Set(grant.code_hash.clone()),
            code_challenge: Set(grant.code_challenge.clone()),
            code_expires_at: Set(grant.code_expires_at),
            created_at: Set(grant.created_at),
            ..Default::default()
        };
        grant::Entity::insert(row).exec(&self.db).await.or_internal("cannot connect the app")?;
        Ok(())
    }

    async fn by_code(&self, hash: &str) -> Result<Option<Grant>> {
        self.find(Condition::all().add(grant::Column::CodeHash.eq(hash))).await
    }

    async fn by_access(&self, hash: &str) -> Result<Option<Grant>> {
        self.find(Condition::all().add(grant::Column::AccessHash.eq(hash))).await
    }

    async fn by_family(&self, hash: &str) -> Result<Option<Grant>> {
        self.find(Condition::all().add(grant::Column::FamilyHash.eq(hash))).await
    }

    async fn set_tokens(&self, id: &str, current: Option<&str>, tokens: &IssuedTokens) -> Result<bool> {
        let held = match current {
            Some(hash) => grant::Column::RefreshHash.eq(hash),
            None => grant::Column::RefreshHash.is_null(),
        };
        let changed = grant::Entity::update_many()
            .col_expr(grant::Column::AccessHash, Expr::value(tokens.access_hash.clone()))
            .col_expr(grant::Column::AccessExpiresAt, Expr::value(tokens.access_expires_at))
            .col_expr(grant::Column::RefreshHash, Expr::value(tokens.refresh_hash.clone()))
            .col_expr(grant::Column::RefreshExpiresAt, Expr::value(tokens.refresh_expires_at))
            .col_expr(grant::Column::FamilyHash, Expr::value(tokens.family_hash.clone()))
            .col_expr(grant::Column::ReplacedHash, Expr::value(tokens.replaced_hash.clone()))
            .col_expr(grant::Column::IssuedAt, Expr::value(tokens.issued_at))
            .filter(grant::Column::Id.eq(id))
            .filter(held)
            .exec(&self.db)
            .await
            .or_internal("cannot store the app's tokens")?;
        Ok(changed.rows_affected == 1)
    }

    async fn for_user(&self, user_id: &str) -> Result<Vec<Grant>> {
        let rows = grant::Entity::find()
            .filter(grant::Column::UserId.eq(user_id))
            .filter(grant::Column::RefreshHash.is_not_null())
            .order_by_desc(grant::Column::CreatedAt)
            .all(&self.db)
            .await
            .or_internal("cannot list the connected apps")?;
        rows.into_iter().map(read).collect()
    }

    async fn touch(&self, id: &str, at: i64) -> Result<()> {
        grant::Entity::update_many()
            .col_expr(grant::Column::LastUsedAt, Expr::value(at))
            .filter(grant::Column::Id.eq(id))
            .exec(&self.db)
            .await
            .or_internal("cannot record the app's use")?;
        Ok(())
    }

    async fn delete(&self, user_id: &str, id: &str) -> Result<()> {
        self.remove(Condition::all().add(grant::Column::Id.eq(id)).add(grant::Column::UserId.eq(user_id))).await
    }

    async fn delete_older(&self, grant: &Grant) -> Result<()> {
        let others = Condition::all()
            .add(grant::Column::UserId.eq(&grant.user_id))
            .add(grant::Column::ClientId.eq(&grant.client_id))
            .add(grant::Column::Id.ne(&grant.id));
        self.remove(others).await
    }

    async fn delete_for_user(&self, user_id: &str) -> Result<()> {
        self.remove(Condition::all().add(grant::Column::UserId.eq(user_id))).await
    }

    async fn tidy(&self, now: i64, clients_before: i64) -> Result<()> {
        let unspent =
            Condition::all().add(grant::Column::RefreshHash.is_null()).add(grant::Column::CodeExpiresAt.lt(now));
        self.remove(Condition::any().add(unspent).add(grant::Column::RefreshExpiresAt.lt(now))).await?;
        let in_use = Query::select().column(grant::Column::ClientId).from(grant::Entity).to_owned();
        client::Entity::delete_many()
            .filter(client::Column::CreatedAt.lt(clients_before))
            .filter(client::Column::Id.not_in_subquery(in_use))
            .exec(&self.db)
            .await
            .or_internal("cannot remove unused apps")?;
        Ok(())
    }
}
