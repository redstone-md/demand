//! Channels and marks on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use voltrs::Result;

use self::entity::{channel, mark};
use crate::app::ResultExt;
use crate::mail::Lang;
use crate::notifications::domain::{Channel, ChannelKind, ChannelRepository, MarkRepository, Preferences, Refusal};

/// The notifications module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateNotifications)]
}

pub struct SqlNotifications {
    db: DatabaseConnection,
}

impl SqlNotifications {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Sets columns of one channel, leaving the others to whoever changes them at the same time.
    async fn change(&self, id: &str, columns: Vec<(channel::Column, Expr)>) -> Result<()> {
        let update = columns
            .into_iter()
            .fold(channel::Entity::update_many(), |update, (column, value)| update.col_expr(column, value));
        update.filter(channel::Column::Id.eq(id)).exec(&self.db).await.or_internal("cannot save the channel")?;
        Ok(())
    }
}

fn choices(preferences: &Preferences) -> String {
    serde_json::to_string(&preferences.choices).unwrap_or_else(|_| "{}".into())
}

impl From<channel::Model> for Channel {
    fn from(row: channel::Model) -> Self {
        Self {
            id: row.id,
            owner_id: row.owner_id,
            kind: ChannelKind::parse(&row.kind),
            preferences: Preferences {
                name: row.name,
                enabled: row.enabled,
                language: Lang::from_locale(&row.language),
                choices: serde_json::from_str(&row.choices).unwrap_or_default(),
            },
            sealed_secret: row.sealed_secret,
            bot: row.bot,
            chat: row.chat,
            place: row.place,
            refused: row.refused.as_deref().and_then(Refusal::parse),
            created_at: row.created_at,
        }
    }
}

#[async_trait]
impl ChannelRepository for SqlNotifications {
    async fn insert(&self, channel: &Channel) -> Result<()> {
        let preferences = &channel.preferences;
        let row = channel::ActiveModel {
            id: Set(channel.id.clone()),
            owner_id: Set(channel.owner_id.clone()),
            kind: Set(channel.kind.as_str().into()),
            name: Set(preferences.name.clone()),
            enabled: Set(preferences.enabled),
            language: Set(preferences.language.code().into()),
            choices: Set(choices(preferences)),
            sealed_secret: Set(channel.sealed_secret.clone()),
            bot: Set(channel.bot.clone()),
            chat: Set(channel.chat.clone()),
            place: Set(channel.place.clone()),
            refused: Set(channel.refused.map(|refusal| refusal.as_str().into())),
            created_at: Set(channel.created_at),
        };
        channel::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the channel")?;
        Ok(())
    }

    async fn get(&self, id: &str) -> Result<Option<Channel>> {
        let row = channel::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot read the channel")?;
        Ok(row.map(Channel::from))
    }

    async fn list(&self, owner_id: &str) -> Result<Vec<Channel>> {
        let rows = channel::Entity::find()
            .filter(channel::Column::OwnerId.eq(owner_id))
            .order_by_asc(channel::Column::CreatedAt)
            .order_by_asc(channel::Column::Id)
            .all(&self.db)
            .await
            .or_internal("cannot list the channels")?;
        Ok(rows.into_iter().map(Channel::from).collect())
    }

    async fn owners(&self) -> Result<Vec<String>> {
        channel::Entity::find()
            .select_only()
            .column(channel::Column::OwnerId)
            .distinct()
            .into_tuple()
            .all(&self.db)
            .await
            .or_internal("cannot list the accounts with channels")
    }

    async fn set_preferences(&self, id: &str, preferences: &Preferences) -> Result<()> {
        let columns = vec![
            (channel::Column::Name, Expr::value(preferences.name.clone())),
            (channel::Column::Enabled, Expr::value(preferences.enabled)),
            (channel::Column::Language, Expr::value(preferences.language.code())),
            (channel::Column::Choices, Expr::value(choices(preferences))),
        ];
        self.change(id, columns).await
    }

    async fn set_chat(&self, id: &str, chat: &str, place: &str) -> Result<()> {
        let columns = vec![(channel::Column::Chat, Expr::value(chat)), (channel::Column::Place, Expr::value(place))];
        self.change(id, columns).await
    }

    async fn set_refused(&self, id: &str, refused: Option<Refusal>) -> Result<()> {
        let refused = refused.map(|refusal| refusal.as_str().to_owned());
        self.change(id, vec![(channel::Column::Refused, Expr::value(refused))]).await
    }

    async fn delete(&self, id: &str) -> Result<()> {
        channel::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the channel")?;
        Ok(())
    }

    async fn delete_owner(&self, owner_id: &str) -> Result<()> {
        channel::Entity::delete_many()
            .filter(channel::Column::OwnerId.eq(owner_id))
            .exec(&self.db)
            .await
            .or_internal("cannot delete the channels")?;
        Ok(())
    }
}

#[async_trait]
impl MarkRepository for SqlNotifications {
    async fn last(&self, key: &str) -> Result<Option<i64>> {
        let row = mark::Entity::find_by_id(key).one(&self.db).await.or_internal("cannot read what was sent")?;
        Ok(row.map(|row| row.sent_at))
    }

    async fn mark(&self, key: &str, at: i64) -> Result<()> {
        let row = mark::ActiveModel { key: Set(key.to_owned()), sent_at: Set(at) };
        mark::Entity::insert(row)
            .on_conflict(OnConflict::column(mark::Column::Key).update_column(mark::Column::SentAt).to_owned())
            .exec(&self.db)
            .await
            .or_internal("cannot record what was sent")?;
        Ok(())
    }

    async fn prune(&self, at: i64) -> Result<()> {
        let old = mark::Entity::delete_many().filter(mark::Column::SentAt.lt(at));
        old.exec(&self.db).await.or_internal("cannot drop old records of what was sent")?;
        Ok(())
    }
}
