//! The egg catalogue on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;

use async_trait::async_trait;
use sea_orm::sea_query::OnConflict;
use sea_orm::{ActiveValue::Set, DatabaseConnection, EntityTrait, QueryOrder};
use voltrs::Result;

use crate::app::ResultExt;
use crate::art::domain::ArtView;
use crate::games::domain::{EggOrigin, EggRecord, EggRepository, EggSummary};

/// The games module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateEggs), Box::new(migration::AddEggOrigin)]
}

pub struct SqlEggs {
    db: DatabaseConnection,
}

impl SqlEggs {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<entity::Listed> for EggSummary {
    fn from(row: entity::Listed) -> Self {
        Self {
            id: row.id,
            name: row.name,
            author: row.author,
            description: row.description,
            format: row.format,
            image: row.image,
            tags: serde_json::from_str(&row.tags).unwrap_or_default(),
            variables: u32::try_from(row.variables).unwrap_or_default(),
            update_url: row.update_url,
            origin: EggOrigin::parse(&row.origin),
            art: ArtView::default(),
            updated_at: row.updated_at,
        }
    }
}

#[async_trait]
impl EggRepository for SqlEggs {
    async fn save(&self, egg: &EggRecord) -> Result<()> {
        let summary = &egg.summary;
        let row = entity::ActiveModel {
            id: Set(summary.id.clone()),
            name: Set(summary.name.clone()),
            author: Set(summary.author.clone()),
            description: Set(summary.description.clone()),
            format: Set(summary.format.clone()),
            image: Set(summary.image.clone()),
            tags: Set(serde_json::to_string(&summary.tags).unwrap_or_else(|_| "[]".into())),
            variables: Set(i32::try_from(summary.variables).unwrap_or(i32::MAX)),
            update_url: Set(summary.update_url.clone()),
            source: Set(egg.source.clone()),
            imported_by: Set(egg.imported_by.clone()),
            origin: Set(summary.origin.as_str().into()),
            updated_at: Set(summary.updated_at),
        };
        let mut upsert = OnConflict::column(entity::Column::Id);
        upsert.update_columns([
            entity::Column::Name,
            entity::Column::Author,
            entity::Column::Description,
            entity::Column::Format,
            entity::Column::Image,
            entity::Column::Tags,
            entity::Column::Variables,
            entity::Column::UpdateUrl,
            entity::Column::Source,
            entity::Column::ImportedBy,
            entity::Column::Origin,
            entity::Column::UpdatedAt,
        ]);
        entity::Entity::insert(row).on_conflict(upsert).exec(&self.db).await.or_internal("cannot save the egg")?;
        Ok(())
    }

    async fn all(&self) -> Result<Vec<EggSummary>> {
        let rows = entity::Entity::find()
            // Names repeat across authors; the id keeps the order stable.
            .order_by_asc(entity::Column::Name)
            .order_by_asc(entity::Column::Id)
            .into_partial_model::<entity::Listed>()
            .all(&self.db)
            .await
            .or_internal("cannot list eggs")?;
        Ok(rows.into_iter().map(EggSummary::from).collect())
    }

    async fn get(&self, id: &str) -> Result<Option<EggRecord>> {
        let row = entity::Entity::find_by_id(id).one(&self.db).await.or_internal("cannot load the egg")?;
        Ok(row.map(|row| {
            let (listed, source, imported_by) = row.split();
            EggRecord { summary: listed.into(), source, imported_by }
        }))
    }

    async fn delete(&self, id: &str) -> Result<()> {
        entity::Entity::delete_by_id(id).exec(&self.db).await.or_internal("cannot delete the egg")?;
        Ok(())
    }
}
