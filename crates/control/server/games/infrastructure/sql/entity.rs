//! The `eggs` table. Times are Unix seconds; tags are a JSON array.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "eggs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(indexed)]
    pub name: String,
    pub author: String,
    #[sea_orm(column_type = "Text")]
    pub description: String,
    pub format: String,
    #[sea_orm(column_type = "Text", nullable)]
    pub image: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub tags: String,
    pub variables: i32,
    #[sea_orm(column_type = "Text", nullable)]
    pub update_url: Option<String>,
    #[sea_orm(column_type = "Text")]
    pub source: String,
    pub imported_by: String,
    /// `builtin`, `imported` or `copy`; added by `AddEggOrigin`.
    pub origin: String,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
