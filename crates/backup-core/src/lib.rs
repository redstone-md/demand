//! Demand's backups as restic repositories written with `rustic_core` through OpenDAL: opening a repository
//! in the owner's storage and reading its snapshots back. The agent writes and restores with it; the
//! standalone `demand-restore` tool restores with it when Demand itself is gone. See
//! `docs/domains/storage.md`.

mod archive;
mod compare;
mod delete;
mod health;
mod location;
mod store;
mod token;

pub use archive::{Archive, SNAPSHOT_ROOT, Totals, totals};
pub use compare::Difference;
pub use delete::delete_repository;
pub use health::{Flaw, diagnose, repair};
pub use location::{Location, OAUTH_SERVICES, S3Location};
pub use store::{Store, WrongPassword, probe, rustic, size};
pub use token::{SharedToken, TokenBackend};
