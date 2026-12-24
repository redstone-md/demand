//! Packs of servers on SQLite, PostgreSQL and MySQL.

mod entity;
mod library;
mod migration;
mod saved;

use async_trait::async_trait;
use sea_orm::sea_query::Expr;
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::{Error, Result};

pub use library::SqlLibrary;

use crate::app::ResultExt;
use crate::packs::domain::{Loader, PackRepository, PackSource, Runtime, ServerPack};

/// The packs module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreatePacks), Box::new(migration::CreateLibrary)]
}

pub struct SqlPacks {
    db: DatabaseConnection,
}

impl SqlPacks {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn pack(row: entity::Model) -> Result<ServerPack> {
    let unknown = || Error::internal("a stored modpack names an unknown source or loader");
    Ok(ServerPack {
        source: PackSource::parse(&row.source).ok_or_else(unknown)?,
        runtime: Runtime {
            loader: Loader::parse(&row.loader).ok_or_else(unknown)?,
            loader_version: row.loader_version,
            game_version: row.game_version,
        },
        server_id: row.server_id,
        project: row.project_id,
        version: row.version_id,
        title: row.title,
        version_name: row.version_name,
        installed_on: row.installed_on,
    })
}

#[async_trait]
impl PackRepository for SqlPacks {
    async fn get(&self, server_id: &str) -> Result<Option<ServerPack>> {
        let row = entity::Entity::find_by_id(server_id).one(&self.db).await.or_internal("cannot read the modpack")?;
        row.map(pack).transpose()
    }

    async fn save(&self, pack: &ServerPack) -> Result<()> {
        self.delete(&pack.server_id).await?;
        let row = entity::ActiveModel {
            server_id: Set(pack.server_id.clone()),
            source: Set(pack.source.as_str().into()),
            project_id: Set(pack.project.clone()),
            version_id: Set(pack.version.clone()),
            title: Set(pack.title.clone()),
            version_name: Set(pack.version_name.clone()),
            loader: Set(pack.runtime.loader.as_str().into()),
            loader_version: Set(pack.runtime.loader_version.clone()),
            game_version: Set(pack.runtime.game_version.clone()),
            installed_on: Set(pack.installed_on.clone()),
        };
        entity::Entity::insert(row).exec(&self.db).await.or_internal("cannot save the modpack")?;
        Ok(())
    }

    async fn mark_installed(&self, server_id: &str, version: &str, machine_id: Option<&str>) -> Result<()> {
        entity::Entity::update_many()
            .col_expr(entity::Column::InstalledOn, Expr::value(machine_id.map(str::to_owned)))
            .filter(entity::Column::ServerId.eq(server_id))
            .filter(entity::Column::VersionId.eq(version))
            .exec(&self.db)
            .await
            .or_internal("cannot save the modpack")?;
        Ok(())
    }

    async fn delete(&self, server_id: &str) -> Result<()> {
        entity::Entity::delete_by_id(server_id).exec(&self.db).await.or_internal("cannot delete the modpack")?;
        Ok(())
    }

    async fn uploads(&self) -> Result<Vec<String>> {
        let rows = entity::Entity::find()
            .filter(entity::Column::Source.eq(PackSource::File.as_str()))
            .all(&self.db)
            .await
            .or_internal("cannot read the modpacks")?;
        Ok(rows.into_iter().map(|row| row.version_id).collect())
    }
}
