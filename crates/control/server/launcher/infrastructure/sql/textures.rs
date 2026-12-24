//! Skins and capes.

use async_trait::async_trait;
use bytes::Bytes;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QuerySelect};
use voltrs::Result;

use super::entity::texture::{ActiveModel, Column, Entity};
use crate::app::ResultExt;
use crate::launcher::domain::{SkinPart, Texture, TextureRepository};

const READ: &str = "cannot read players' skins";
const SAVE: &str = "cannot save a player's skin";

pub struct SqlTextures {
    db: DatabaseConnection,
}

impl SqlTextures {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl TextureRepository for SqlTextures {
    async fn put(&self, texture: &Texture, png: &[u8]) -> Result<()> {
        let row = ActiveModel {
            player_id: Set(texture.player_id.clone()),
            part: Set(texture.part.as_str().into()),
            sha256: Set(texture.sha256.clone()),
            slim: Set(texture.slim),
            png: Set(png.to_vec()),
        };
        let mut conflict = OnConflict::columns([Column::PlayerId, Column::Part]);
        conflict.update_columns([Column::Sha256, Column::Slim, Column::Png]);
        let saved = Entity::insert(row).on_conflict(conflict).exec_without_returning(&self.db).await;
        saved.or_internal(SAVE).map(drop)
    }

    async fn take_off(&self, player_id: &str, part: Option<SkinPart>) -> Result<()> {
        let mut dropped = Entity::delete_many().filter(Column::PlayerId.eq(player_id));
        if let Some(part) = part {
            dropped = dropped.filter(Column::Part.eq(part.as_str()));
        }
        dropped.exec(&self.db).await.or_internal(SAVE).map(drop)
    }

    async fn of(&self, player_ids: &[String]) -> Result<Vec<Texture>> {
        let mut found = Vec::new();
        for some in player_ids.chunks(200) {
            let rows = Entity::find()
                .select_only()
                .columns([Column::PlayerId, Column::Part, Column::Sha256, Column::Slim])
                .filter(Column::PlayerId.is_in(some))
                .into_tuple::<(String, String, String, bool)>()
                .all(&self.db)
                .await;
            found.extend(rows.or_internal(READ)?.into_iter().filter_map(|(player_id, part, sha256, slim)| {
                Some(Texture { player_id, part: SkinPart::parse(&part)?, sha256, slim })
            }));
        }
        Ok(found)
    }

    async fn picture(&self, sha256: &str) -> Result<Option<Bytes>> {
        let row = Entity::find().filter(Column::Sha256.eq(sha256)).one(&self.db).await;
        Ok(row.or_internal(READ)?.map(|row| row.png.into()))
    }
}
