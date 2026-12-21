//! Storage of the auth module: SQL, and Redis for sessions.

#[cfg(feature = "redis")]
mod redis_sessions;
#[cfg(feature = "sql")]
mod sql;

use std::sync::Arc;

use crate::app::Services;
use crate::auth::domain::{
    AccountRepository, ApiTokenRepository, SessionRepository, SettingRepository, TokenRepository, UserRepository,
};
use crate::cache::Cache;
use crate::db::Database;

#[cfg(feature = "sql")]
pub use sql::migrations;

/// The repositories for the configured database; sessions go to Redis when the cache is Redis.
pub struct Repositories {
    pub users: Arc<dyn UserRepository>,
    pub accounts: Arc<dyn AccountRepository>,
    pub tokens: Arc<dyn TokenRepository>,
    pub sessions: Arc<dyn SessionRepository>,
    pub settings: Arc<dyn SettingRepository>,
    pub api_tokens: Arc<dyn ApiTokenRepository>,
}

impl Repositories {
    pub fn new(services: &Services) -> Self {
        let repositories = match &services.db {
            #[cfg(feature = "sql")]
            Database::Sql(db) => Self {
                users: Arc::new(sql::SqlUsers::new(db.clone())),
                accounts: Arc::new(sql::SqlAccounts::new(db.clone())),
                tokens: Arc::new(sql::SqlTokens::new(db.clone())),
                sessions: Arc::new(sql::SqlSessions::new(db.clone())),
                settings: Arc::new(sql::SqlSettings::new(db.clone())),
                api_tokens: Arc::new(sql::SqlApiTokens::new(db.clone())),
            },
        };
        Self { sessions: session_store(&services.cache).unwrap_or(repositories.sessions), ..repositories }
    }
}

fn session_store(cache: &Cache) -> Option<Arc<dyn SessionRepository>> {
    match cache {
        #[cfg(feature = "redis")]
        Cache::Redis(redis) => Some(Arc::new(redis_sessions::RedisSessions::new(redis.clone()))),
        _ => None,
    }
}
