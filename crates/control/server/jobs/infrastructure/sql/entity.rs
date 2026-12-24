//! `server_jobs`: one row for each job in progress.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_jobs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: String,
    #[sea_orm(indexed)]
    pub server_id: String,
    /// `restart`, `swap`, `wake`, `knock`, `backup` or `release`.
    pub kind: String,
    pub name: String,
    pub actor_id: Option<String>,
    pub create_machine: bool,
    pub detail: Option<String>,
    /// Unix milliseconds.
    pub made_at: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
