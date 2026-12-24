//! The `saved_packs` table: the packs an account keeps.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "saved_packs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(indexed)]
    pub owner_id: String,
    pub sha512: String,
    pub title: String,
    pub version_name: String,
    #[sea_orm(column_type = "Text")]
    pub summary: String,
    pub loader: String,
    pub game_version: String,
    pub size: i64,
    /// The server it was made of; empty for an upload.
    pub server_name: Option<String>,
    pub created_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
