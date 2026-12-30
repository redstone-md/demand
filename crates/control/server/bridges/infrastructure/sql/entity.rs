//! The `server_bridges` table: at most one bridge per server.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_bridges")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub server_id: String,
    #[sea_orm(indexed)]
    pub machine_id: String,
    pub port: i32,
    pub transport: String,
    /// Always "tunnel"; kept for databases that stored "direct" before bridges only used links.
    pub mode: String,
    pub links: i32,
    pub proxy_protocol: bool,
    pub create_machine: bool,
    pub public_host: Option<String>,
    pub language: String,
    pub start_seconds: i32,
    /// The address at the owner's entrance.
    pub entrance: bool,
    pub wakes: bool,
    /// What waiting players see: an island, and the owner's words or nothing.
    pub island: String,
    pub waiting_title: String,
    pub waiting_hint: String,
    /// Whose join starts the server, the players the owner wrote down, and the whitelist as last read.
    pub wakers: String,
    #[sea_orm(column_type = "Text", nullable)]
    pub wake_listed: Option<String>,
    #[sea_orm(column_type = "Text", nullable)]
    pub wake_whitelist: Option<String>,
    pub updated_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
