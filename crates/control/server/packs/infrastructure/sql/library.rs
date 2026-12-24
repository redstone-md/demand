//! The packs people keep, on SQLite, PostgreSQL and MySQL.

use async_trait::async_trait;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, QuerySelect};
use uuid::Uuid;
use voltrs::{Error, Result};

use super::saved::{ActiveModel, Column, Entity, Model};
use crate::app::ResultExt;
use crate::packs::domain::{LibraryRepository, Loader, SavedPack};

const UNREAD: &str = "cannot read the saved modpacks";
const UNSAVED: &str = "cannot save the modpack";
const UNDELETED: &str = "cannot delete the modpack";

pub struct SqlLibrary {
    db: DatabaseConnection,
}

impl SqlLibrary {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn pack(row: Model) -> Result<SavedPack> {
    Ok(SavedPack {
        loader: Loader::parse(&row.loader).ok_or_else(|| Error::internal("a saved modpack has an unknown loader"))?,
        size: u64::try_from(row.size).unwrap_or_default(),
        owner_id: row.owner_id,
        sha512: row.sha512,
        title: row.title,
        version_name: row.version_name,
        summary: row.summary,
        game_version: row.game_version,
        server_name: row.server_name,
        created_at: row.created_at,
    })
}

#[async_trait]
impl LibraryRepository for SqlLibrary {
    async fn list(&self, owner_id: &str) -> Result<Vec<SavedPack>> {
        let rows = Entity::find()
            .filter(Column::OwnerId.eq(owner_id))
            .order_by_desc(Column::CreatedAt)
            .order_by_desc(Column::Id)
            .all(&self.db)
            .await
            .or_internal(UNREAD)?;
        rows.into_iter().map(pack).collect()
    }

    async fn save(&self, pack: &SavedPack) -> Result<()> {
        self.delete(&pack.owner_id, &pack.sha512).await?;
        let row = ActiveModel {
            id: Set(Uuid::now_v7().to_string()),
            owner_id: Set(pack.owner_id.clone()),
            sha512: Set(pack.sha512.clone()),
            title: Set(pack.title.clone()),
            version_name: Set(pack.version_name.clone()),
            summary: Set(pack.summary.clone()),
            loader: Set(pack.loader.as_str().into()),
            game_version: Set(pack.game_version.clone()),
            size: Set(i64::try_from(pack.size).unwrap_or(i64::MAX)),
            server_name: Set(pack.server_name.clone()),
            created_at: Set(pack.created_at),
        };
        Entity::insert(row).exec(&self.db).await.or_internal(UNSAVED)?;
        Ok(())
    }

    async fn delete(&self, owner_id: &str, sha512: &str) -> Result<()> {
        let own = Entity::delete_many().filter(Column::OwnerId.eq(owner_id)).filter(Column::Sha512.eq(sha512));
        own.exec(&self.db).await.or_internal(UNDELETED)?;
        Ok(())
    }

    async fn forget_owner(&self, owner_id: &str) -> Result<()> {
        let own = Entity::delete_many().filter(Column::OwnerId.eq(owner_id));
        own.exec(&self.db).await.or_internal(UNDELETED)?;
        Ok(())
    }

    async fn files(&self) -> Result<Vec<String>> {
        let files = Entity::find().select_only().column(Column::Sha512).into_tuple();
        files.all(&self.db).await.or_internal(UNREAD)
    }
}
