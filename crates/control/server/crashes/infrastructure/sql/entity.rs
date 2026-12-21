//! The `server_crashes` table: the last few crashes of each server; `lines` is a JSON array of strings.

use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "server_crashes")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub server_id: String,
    /// Unix milliseconds by the machine's clock.
    #[sea_orm(primary_key, auto_increment = false)]
    pub at_ms: i64,
    /// `install`, `start` or `run`.
    pub stage: String,
    pub exit_code: Option<i64>,
    pub oom_killed: bool,
    pub uptime_seconds: i64,
    #[sea_orm(column_type = "Text")]
    pub lines: String,
    #[sea_orm(column_type = "Text")]
    pub error: String,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
