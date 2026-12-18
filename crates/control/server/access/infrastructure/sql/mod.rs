//! Access repositories on SQLite, PostgreSQL and MySQL.

mod entity;
mod grants;
mod invites;
mod migration;
mod rights;

pub use grants::SqlGrants;
pub use invites::SqlInvites;

/// The access module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![Box::new(migration::CreateAccessTables)]
}
