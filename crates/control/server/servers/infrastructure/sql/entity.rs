//! The `servers` table. Times are Unix seconds; variables are a JSON array of `{env, value}`.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "servers")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(indexed)]
    pub owner_id: String,
    pub name: String,
    #[sea_orm(indexed)]
    pub egg_id: String,
    pub egg_name: String,
    #[sea_orm(column_type = "Text")]
    pub image: String,
    pub memory_mb: i32,
    #[sea_orm(indexed)]
    pub machine_id: Option<String>,
    pub port: i32,
    pub auto_placed: bool,
    pub auto_spot: bool,
    pub auto_cloud: bool,
    pub idle_after: i32,
    /// `sleep`, `release`, or empty for the default.
    pub idle_policy: String,
    pub restore_pending: bool,
    pub eula_accepted: bool,
    pub auto_restart: bool,
    #[sea_orm(column_type = "Text")]
    pub variables: String,
    /// A JSON array of `{port, name}`.
    #[sea_orm(column_type = "Text", nullable)]
    pub own_ports: Option<String>,
    pub state: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
