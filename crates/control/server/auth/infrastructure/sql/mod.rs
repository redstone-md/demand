//! Auth repositories on SQLite, PostgreSQL and MySQL.

mod api_tokens;
mod entities;
mod migration;
mod records;
mod settings;
mod users;

pub use api_tokens::SqlApiTokens;
pub use records::{SqlAccounts, SqlSessions, SqlTokens};
pub use settings::SqlSettings;
pub use users::SqlUsers;

/// The auth module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateAuthTables),
        Box::new(migration::CreateInstanceSettings),
        Box::new(migration::CreateApiTokens),
    ]
}
