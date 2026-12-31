//! Servers in the launcher, and digests of files on the web.

use std::collections::HashMap;

use async_trait::async_trait;
use sea_orm::sea_query::{Expr, OnConflict};
use sea_orm::{ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use voltrs::Result;

use super::entity::{choice, digest, server};
use crate::app::ResultExt;
use crate::launcher::application::{DigestBook, Digested};
use crate::launcher::domain::{LauncherServer, LauncherServerRepository, Scene};

/// Digests asked for or stored in one statement.
const CHUNK: usize = 200;

pub struct SqlServers {
    db: DatabaseConnection,
}

impl SqlServers {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

impl From<server::Model> for LauncherServer {
    fn from(row: server::Model) -> Self {
        Self {
            server_id: row.server_id,
            owner_id: row.owner_id,
            enabled: row.enabled,
            description: row.description,
            own_mods: row.own_mods,
            starts: row.starts,
            online_before: row.online_before,
            restore: row.restore,
            address: row.address,
            own_resource_packs: row.own_resource_packs,
            own_shaders: row.own_shaders,
            scene: row.scene.as_deref().and_then(Scene::parse),
        }
    }
}

#[async_trait]
impl LauncherServerRepository for SqlServers {
    async fn get(&self, server_id: &str) -> Result<Option<LauncherServer>> {
        let row = server::Entity::find_by_id(server_id).one(&self.db).await;
        Ok(row.or_internal("cannot read the launcher's server")?.map(LauncherServer::from))
    }

    async fn enabled(&self) -> Result<Vec<LauncherServer>> {
        let rows = server::Entity::find().filter(server::Column::Enabled.eq(true)).all(&self.db).await;
        Ok(rows.or_internal("cannot read the launcher's servers")?.into_iter().map(LauncherServer::from).collect())
    }

    async fn save(&self, stored: &LauncherServer) -> Result<()> {
        let row = server::ActiveModel {
            server_id: Set(stored.server_id.clone()),
            owner_id: Set(stored.owner_id.clone()),
            enabled: Set(stored.enabled),
            description: Set(stored.description.clone()),
            own_mods: Set(stored.own_mods),
            starts: Set(stored.starts),
            online_before: Set(stored.online_before),
            restore: Set(stored.restore),
            address: Set(stored.address.clone()),
            own_resource_packs: Set(stored.own_resource_packs),
            own_shaders: Set(stored.own_shaders),
            scene: Set(stored.scene.map(|scene| scene.as_str().to_owned())),
        };
        let mut conflict = OnConflict::column(server::Column::ServerId);
        conflict.update_columns([
            server::Column::Enabled,
            server::Column::Description,
            server::Column::OwnMods,
            server::Column::Starts,
            server::Column::OnlineBefore,
            server::Column::Restore,
            server::Column::Address,
            server::Column::OwnResourcePacks,
            server::Column::OwnShaders,
            server::Column::Scene,
        ]);
        let saved = server::Entity::insert(row).on_conflict(conflict).exec_without_returning(&self.db).await;
        saved.or_internal("cannot save the launcher's server").map(drop)
    }

    async fn note_address(&self, server_id: &str, address: &str) -> Result<()> {
        let noted = server::Entity::update_many()
            .col_expr(server::Column::Address, Expr::value(address))
            .filter(server::Column::ServerId.eq(server_id));
        noted.exec(&self.db).await.or_internal("cannot note the server's address").map(drop)
    }

    async fn note_checks(&self, server_id: &str, online_before: Option<bool>, restore: bool) -> Result<()> {
        let noted = server::Entity::update_many()
            .col_expr(server::Column::OnlineBefore, Expr::value(online_before))
            .col_expr(server::Column::Restore, Expr::value(restore))
            .filter(server::Column::ServerId.eq(server_id));
        noted.exec(&self.db).await.or_internal("cannot note how the server checks accounts").map(drop)
    }

    async fn choices(&self, server_id: &str) -> Result<HashMap<String, bool>> {
        let rows = choice::Entity::find().filter(choice::Column::ServerId.eq(server_id)).all(&self.db).await;
        let rows = rows.or_internal("cannot read the choice of mods")?;
        Ok(rows.into_iter().map(|row| (row.mod_key, row.optional)).collect())
    }

    async fn choose(&self, server_id: &str, choices: &[(String, bool)]) -> Result<()> {
        for chunk in choices.chunks(CHUNK) {
            let rows = chunk.iter().map(|(key, optional)| choice::ActiveModel {
                server_id: Set(server_id.to_owned()),
                mod_key: Set(key.clone()),
                optional: Set(*optional),
            });
            let mut conflict = OnConflict::columns([choice::Column::ServerId, choice::Column::ModKey]);
            conflict.update_column(choice::Column::Optional);
            let saved = choice::Entity::insert_many(rows).on_conflict(conflict).exec_without_returning(&self.db).await;
            saved.or_internal("cannot save the choice of mods")?;
        }
        Ok(())
    }

    async fn delete(&self, server_id: &str) -> Result<()> {
        let choices = choice::Entity::delete_many().filter(choice::Column::ServerId.eq(server_id));
        choices.exec(&self.db).await.or_internal("cannot delete the choice of mods")?;
        let deleted = server::Entity::delete_by_id(server_id).exec(&self.db).await;
        deleted.or_internal("cannot delete the launcher's server").map(drop)
    }
}

pub struct SqlDigests {
    db: DatabaseConnection,
}

impl SqlDigests {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[async_trait]
impl DigestBook for SqlDigests {
    async fn known(&self, published: &[String]) -> Result<HashMap<String, Digested>> {
        let mut known = HashMap::new();
        for chunk in published.chunks(CHUNK) {
            let rows = digest::Entity::find().filter(digest::Column::Published.is_in(chunk)).all(&self.db).await;
            known.extend(rows.or_internal("cannot read known files")?.into_iter().map(|row| {
                (row.published, Digested { sha256: row.sha256, size: u64::try_from(row.size).unwrap_or_default() })
            }));
        }
        Ok(known)
    }

    async fn learn(&self, published: &str, file: &Digested) -> Result<()> {
        let row = digest::ActiveModel {
            published: Set(published.to_owned()),
            sha256: Set(file.sha256.clone()),
            size: Set(i64::try_from(file.size).unwrap_or(i64::MAX)),
        };
        let mut conflict = OnConflict::column(digest::Column::Published);
        // The same file has the same digest; written again, since MySQL has no plain "do nothing".
        conflict.update_column(digest::Column::Sha256);
        let saved = digest::Entity::insert(row).on_conflict(conflict).exec_without_returning(&self.db).await;
        saved.or_internal("cannot note a file").map(drop)
    }
}
