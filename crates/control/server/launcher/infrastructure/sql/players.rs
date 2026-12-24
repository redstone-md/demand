//! Players, their invites and their sessions.

use async_trait::async_trait;
use sea_orm::TransactionTrait;
use sea_orm::sea_query::{Expr, ExprTrait};
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, SqlErr,
};
use voltrs::Result;

use super::entity::{invite, player, texture, token};
use crate::app::ResultExt;
use crate::launcher::domain::{Invite, Player, PlayerRepository, Token, TokenKind};

const READ: &str = "cannot read the launcher's players";
const SAVE: &str = "cannot save the launcher's player";
const INVITES: &str = "cannot read the launcher's invites";

pub struct SqlPlayers {
    db: DatabaseConnection,
}

impl SqlPlayers {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    async fn one(&self, filter: Condition) -> Result<Option<Player>> {
        let row = player::Entity::find().filter(filter).one(&self.db).await.or_internal(READ)?;
        Ok(row.map(Player::from))
    }
}

fn key(owner_id: &str, name: &str) -> String {
    format!("{owner_id}:{}", name.to_ascii_lowercase())
}

impl From<player::Model> for Player {
    fn from(row: player::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            name: row.name,
            profile_id: row.profile_id,
            password_hash: row.password_hash,
            blocked: row.blocked,
            reset: row.reset_hash.zip(row.reset_until),
            created_at: row.created_at,
            seen_at: row.seen_at,
        }
    }
}

impl From<invite::Model> for Invite {
    fn from(row: invite::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            code: row.code,
            name: row.name,
            uses_left: u32::try_from(row.uses_left).unwrap_or_default(),
            created_at: row.created_at,
            expires_at: row.expires_at,
        }
    }
}

#[async_trait]
impl PlayerRepository for SqlPlayers {
    async fn register(&self, new: &Player, invite_id: &str) -> Result<bool> {
        let all = self.db.begin().await.or_internal(SAVE)?;
        let used = invite::Entity::update_many()
            .col_expr(invite::Column::UsesLeft, Expr::col(invite::Column::UsesLeft).sub(1))
            .filter(invite::Column::Id.eq(invite_id))
            .filter(invite::Column::UsesLeft.gt(0))
            .exec(&all)
            .await
            .or_internal(SAVE)?;
        if used.rows_affected == 0 {
            return Ok(false);
        }
        let row = player::ActiveModel {
            id: Set(new.id.clone()),
            owner_id: Set(new.owner_id.clone()),
            name: Set(new.name.clone()),
            name_key: Set(key(&new.owner_id, &new.name)),
            profile_id: Set(new.profile_id.clone()),
            password_hash: Set(new.password_hash.clone()),
            blocked: Set(false),
            reset_hash: Set(None),
            reset_until: Set(None),
            created_at: Set(new.created_at),
            seen_at: Set(new.seen_at),
        };
        match player::Entity::insert(row).exec_without_returning(&all).await {
            Ok(_) => {}
            // Dropping the transaction gives the invite its use back.
            Err(error) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => return Ok(false),
            Err(error) => return Err(error).or_internal(SAVE),
        }
        all.commit().await.or_internal(SAVE)?;
        Ok(true)
    }

    async fn player(&self, id: &str) -> Result<Option<Player>> {
        self.one(Condition::all().add(player::Column::Id.eq(id))).await
    }

    async fn by_name(&self, owner_id: &str, name: &str) -> Result<Option<Player>> {
        self.one(Condition::all().add(player::Column::NameKey.eq(key(owner_id, name)))).await
    }

    async fn by_profile(&self, owner_id: &str, profile_id: &str) -> Result<Option<Player>> {
        let mine = Condition::all().add(player::Column::OwnerId.eq(owner_id));
        self.one(mine.add(player::Column::ProfileId.eq(profile_id))).await
    }

    async fn players(&self, owner_id: &str) -> Result<Vec<Player>> {
        let found = player::Entity::find()
            .filter(player::Column::OwnerId.eq(owner_id))
            .order_by_asc(player::Column::NameKey)
            .all(&self.db)
            .await;
        Ok(found.or_internal(READ)?.into_iter().map(Player::from).collect())
    }

    async fn save(&self, changed: &Player) -> Result<()> {
        let (hash, until) = changed.reset.clone().unzip();
        let row = player::ActiveModel {
            id: Set(changed.id.clone()),
            password_hash: Set(changed.password_hash.clone()),
            blocked: Set(changed.blocked),
            reset_hash: Set(hash),
            reset_until: Set(until),
            ..Default::default()
        };
        player::Entity::update(row).exec(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn seen(&self, id: &str, at: i64) -> Result<()> {
        let update = player::Entity::update_many().col_expr(player::Column::SeenAt, Expr::value(at));
        update.filter(player::Column::Id.eq(id)).exec(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn delete(&self, id: &str) -> Result<()> {
        let all = self.db.begin().await.or_internal(SAVE)?;
        let tokens = token::Entity::delete_many().filter(token::Column::PlayerId.eq(id));
        tokens.exec(&all).await.or_internal(SAVE)?;
        let textures = texture::Entity::delete_many().filter(texture::Column::PlayerId.eq(id));
        textures.exec(&all).await.or_internal(SAVE)?;
        player::Entity::delete_by_id(id).exec(&all).await.or_internal(SAVE)?;
        all.commit().await.or_internal(SAVE)
    }

    async fn invite_by_code(&self, owner_id: &str, code: &str) -> Result<Option<Invite>> {
        let found = invite::Entity::find()
            .filter(invite::Column::OwnerId.eq(owner_id))
            .filter(invite::Column::Code.eq(code))
            .one(&self.db)
            .await;
        Ok(found.or_internal(INVITES)?.map(Invite::from))
    }

    async fn invites(&self, owner_id: &str, now: i64) -> Result<Vec<Invite>> {
        let over = invite::Column::ExpiresAt.lte(now).or(invite::Column::UsesLeft.lte(0));
        invite::Entity::delete_many().filter(over).exec(&self.db).await.or_internal(INVITES)?;
        let found = invite::Entity::find()
            .filter(invite::Column::OwnerId.eq(owner_id))
            .order_by_desc(invite::Column::CreatedAt)
            .all(&self.db)
            .await;
        Ok(found.or_internal(INVITES)?.into_iter().map(Invite::from).collect())
    }

    async fn add_invite(&self, new: &Invite) -> Result<()> {
        let row = invite::ActiveModel {
            id: Set(new.id.clone()),
            owner_id: Set(new.owner_id.clone()),
            code: Set(new.code.clone()),
            name: Set(new.name.clone()),
            uses_left: Set(i32::try_from(new.uses_left).unwrap_or(i32::MAX)),
            created_at: Set(new.created_at),
            expires_at: Set(new.expires_at),
        };
        let saved = invite::Entity::insert(row).exec_without_returning(&self.db).await;
        saved.or_internal("cannot save the launcher's invite").map(drop)
    }

    async fn delete_invite(&self, owner_id: &str, id: &str) -> Result<()> {
        let mine = invite::Entity::delete_many().filter(invite::Column::OwnerId.eq(owner_id));
        mine.filter(invite::Column::Id.eq(id)).exec(&self.db).await.or_internal(INVITES).map(drop)
    }

    async fn add_token(&self, new: &Token) -> Result<()> {
        let row = token::ActiveModel {
            digest: Set(new.digest.clone()),
            player_id: Set(new.player_id.clone()),
            kind: Set(new.kind.as_str().into()),
            client_token: Set(new.client_token.clone()),
            expires_at: Set(new.expires_at),
        };
        let now = crate::app::now();
        let old = token::Entity::delete_many().filter(token::Column::ExpiresAt.lte(now)).exec(&self.db).await;
        old.or_internal(SAVE)?;
        token::Entity::insert(row).exec_without_returning(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn by_token(&self, digest: &str, kind: TokenKind, now: i64) -> Result<Option<(Player, String)>> {
        let row = token::Entity::find_by_id(digest).one(&self.db).await.or_internal(READ)?;
        let Some(row) = row.filter(|row| row.kind == kind.as_str() && row.expires_at > now) else { return Ok(None) };
        Ok(self.player(&row.player_id).await?.map(|player| (player, row.client_token)))
    }

    async fn drop_token(&self, digest: &str) -> Result<()> {
        token::Entity::delete_by_id(digest).exec(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn drop_tokens(&self, player_id: &str, kept: Option<&str>) -> Result<()> {
        let mut dropped = token::Entity::delete_many().filter(token::Column::PlayerId.eq(player_id));
        if let Some(kept) = kept {
            dropped = dropped.filter(token::Column::Digest.ne(kept));
        }
        dropped.exec(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn drop_games(&self, player_id: &str) -> Result<()> {
        let games = token::Entity::delete_many().filter(token::Column::Kind.eq(TokenKind::Game.as_str()));
        games.filter(token::Column::PlayerId.eq(player_id)).exec(&self.db).await.or_internal(SAVE).map(drop)
    }
}
