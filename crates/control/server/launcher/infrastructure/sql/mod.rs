//! The launcher's records on SQLite, PostgreSQL and MySQL.

mod entity;
mod migration;
mod players;
mod servers;
mod textures;

pub use players::SqlPlayers;
pub use servers::{SqlDigests, SqlServers};
pub use textures::SqlTextures;

/// The launcher module's schema changes, in order.
pub fn migrations() -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
    vec![
        Box::new(migration::CreateLauncher),
        Box::new(migration::CreateTextures),
        Box::new(migration::AddChoices),
        Box::new(migration::AddScene),
    ]
}
