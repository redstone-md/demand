//! Connected apps on SQLite, PostgreSQL and MySQL.

mod entities;
mod grants;
mod migration;

pub use grants::SqlConnections;

/// The module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateConnections)]
}
