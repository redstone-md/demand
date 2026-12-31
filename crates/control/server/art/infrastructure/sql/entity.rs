//! The `custom_art` table: at most one row per slot of a server or an egg.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "custom_art")]
pub struct Model {
    /// `server`, `egg`, `voice` or `launcher`.
    #[sea_orm(primary_key, auto_increment = false)]
    pub scope: String,
    #[sea_orm(primary_key, auto_increment = false)]
    pub subject_id: String,
    /// `banner` or `icon`.
    #[sea_orm(primary_key, auto_increment = false)]
    pub slot: String,
    /// The chosen design; `NULL` for an upload.
    pub preset: Option<String>,
    /// The random id in the picture's address; a new upload gets a new one.
    #[sea_orm(indexed)]
    pub image_id: Option<String>,
    /// The picture; its type is read from its first bytes.
    pub content: Option<Vec<u8>>,
    /// Unix seconds.
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
