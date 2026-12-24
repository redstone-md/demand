//! The `server_packs` table: the pack each server is made from.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_packs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub server_id: String,
    /// `modrinth`, `curseforge` or `file`.
    pub source: String,
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub version_name: String,
    pub loader: String,
    pub loader_version: String,
    pub game_version: String,
    /// The machine that has this version installed.
    pub installed_on: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
