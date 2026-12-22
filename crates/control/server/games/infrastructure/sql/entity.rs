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

/// A row without the egg's source, which can be a megabyte: lists do not need it.
#[derive(Clone, Debug, DerivePartialModel)]
#[sea_orm(entity = "Entity")]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub format: String,
    pub image: Option<String>,
    pub tags: String,
    pub variables: i32,
    pub update_url: Option<String>,
    pub origin: String,
    pub updated_at: i64,
}

impl Model {
    /// The listed part, the source and who imported it.
    pub fn split(self) -> (Listed, String, String) {
        let listed = Listed {
            id: self.id,
            name: self.name,
            author: self.author,
            description: self.description,
            format: self.format,
            image: self.image,
            tags: self.tags,
            variables: self.variables,
            update_url: self.update_url,
            origin: self.origin,
            updated_at: self.updated_at,
        };
        (listed, self.source, self.imported_by)
    }
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
