//! Chosen pictures on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{
    ActiveValue::Set, ColumnTrait, Condition, DatabaseConnection, EntityTrait, FromQueryResult, QueryFilter,
    QuerySelect,
};
use voltrs::Result;

use crate::app::{ResultExt, now};
use crate::art::application::sniff;
use crate::art::domain::{ArtChoice, ArtRepository, ArtScope, ArtSlot, ArtSource, Picture};

/// The art module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateCustomArt)]
}

pub struct SqlArt {
    db: DatabaseConnection,
}

impl SqlArt {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

/// A row without its picture, so a list never reads megabytes.
#[derive(FromQueryResult)]
struct ChoiceRow {
    scope: String,
    subject_id: String,
    slot: String,
    preset: Option<String>,
    image_id: Option<String>,
}

impl ChoiceRow {
    fn choice(self) -> Option<ArtChoice> {
        Some(ArtChoice {
            scope: ArtScope::parse(&self.scope)?,
            subject_id: self.subject_id,
            slot: ArtSlot::parse(&self.slot)?,
            source: match self.preset {
                Some(preset) => ArtSource::Preset(preset),
                None => ArtSource::Image(self.image_id?),
            },
        })
    }
}

/// The rows of these subjects in one scope.
fn subjects(scope: ArtScope, ids: &[&str]) -> Condition {
    Condition::all()
        .add(entity::Column::Scope.eq(scope.as_str()))
        .add(entity::Column::SubjectId.is_in(ids.iter().copied()))
}

#[async_trait]
impl ArtRepository for SqlArt {
    async fn save(&self, choice: &ArtChoice, picture: Option<Picture>) -> Result<()> {
        let (preset, image_id) = match &choice.source {
            ArtSource::Preset(preset) => (Some(preset.clone()), None),
            ArtSource::Image(id) => (None, Some(id.clone())),
        };
        let row = entity::ActiveModel {
            scope: Set(choice.scope.as_str().into()),
            subject_id: Set(choice.subject_id.clone()),
            slot: Set(choice.slot.as_str().into()),
            preset: Set(preset),
            image_id: Set(image_id),
            content: Set(picture.map(|picture| picture.bytes.to_vec())),
            updated_at: Set(now()),
        };
        let mut upsert = OnConflict::columns([entity::Column::Scope, entity::Column::SubjectId, entity::Column::Slot]);
        upsert.update_columns([
            entity::Column::Preset,
            entity::Column::ImageId,
            entity::Column::Content,
            entity::Column::UpdatedAt,
        ]);
        entity::Entity::insert(row)
            .on_conflict(upsert)
            .exec_without_returning(&self.db)
            .await
            .or_internal("cannot save the picture")?;
        Ok(())
    }

    async fn of(&self, servers: &[&str], eggs: &[&str]) -> Result<Vec<ArtChoice>> {
        let rows = entity::Entity::find()
            .select_only()
            .columns([
                entity::Column::Scope,
                entity::Column::SubjectId,
                entity::Column::Slot,
                entity::Column::Preset,
                entity::Column::ImageId,
            ])
            .filter(Condition::any().add(subjects(ArtScope::Server, servers)).add(subjects(ArtScope::Egg, eggs)))
            .into_model::<ChoiceRow>()
            .all(&self.db)
            .await
            .or_internal("cannot list pictures")?;
        Ok(rows.into_iter().filter_map(ChoiceRow::choice).collect())
    }

    async fn picture(&self, id: &str) -> Result<Option<Picture>> {
        let row = entity::Entity::find()
            .filter(entity::Column::ImageId.eq(id))
            .one(&self.db)
            .await
            .or_internal("cannot load the picture")?;
        Ok(row.and_then(|row| row.content).and_then(|content| {
            let (_, content_type) = sniff(&content)?;
            Some(Picture { content_type, bytes: content.into() })
        }))
    }

    async fn remove(&self, scope: ArtScope, subject_id: &str, slot: Option<ArtSlot>) -> Result<()> {
        let mut rows = subjects(scope, &[subject_id]);
        if let Some(slot) = slot {
            rows = rows.add(entity::Column::Slot.eq(slot.as_str()));
        } else if scope == ArtScope::Server {
            let channels = Condition::all()
                .add(entity::Column::Scope.eq(ArtScope::Voice.as_str()))
                .add(entity::Column::SubjectId.starts_with(format!("{subject_id}/")));
            rows = Condition::any().add(rows).add(channels);
        }
        entity::Entity::delete_many().filter(rows).exec(&self.db).await.or_internal("cannot remove the picture")?;
        Ok(())
    }
}
