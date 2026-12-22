//! Accounts: email and password, OAuth providers, email verification, password reset, sessions and admin.

pub mod application;
pub mod domain;
mod infrastructure;
pub(crate) mod oauth;
pub mod presentation;

use std::sync::Arc;

use voltrs::App;

use crate::app::{Module, Services};
use application::{AccountService, ApiTokenService, OAuthLinker, RecoveryService, SessionService};
use infrastructure::Repositories;
use oauth::OAuthProviders;

/// The auth services, registered as one piece of state: `ctx.state::<Auth>()`.
pub struct Auth {
    pub accounts: Arc<AccountService>,
    pub sessions: SessionService,
    pub api_tokens: ApiTokenService,
    pub recovery: Arc<RecoveryService>,
    pub linker: OAuthLinker,
    pub providers: OAuthProviders,
}

/// Accounts for other modules, such as registering the person who opened an invite.
pub fn accounts(services: &Services) -> Arc<AccountService> {
    let repos = Arc::new(Repositories::new(services));
    let recovery =
        Arc::new(RecoveryService::new(repos.clone(), services.mailer.clone(), services.config.app_url.clone()));
    Arc::new(AccountService::new(repos, recovery))
}

/// The instance's settings, for modules that keep one there.
pub fn settings(services: &Services) -> Arc<dyn domain::SettingRepository> {
    Repositories::new(services).settings
}

pub struct AuthModule;

#[async_trait::async_trait]
impl Module for AuthModule {
    fn name(&self) -> &'static str {
        "auth"
    }

    #[cfg(feature = "sql")]
    fn migrations(&self) -> Vec<Box<dyn sea_orm_migration::MigrationTrait>> {
        infrastructure::migrations()
    }

    fn register(&self, app: App, services: &Services) -> App {
        let repos = Arc::new(Repositories::new(services));
        let recovery =
            Arc::new(RecoveryService::new(repos.clone(), services.mailer.clone(), services.config.app_url.clone()));
        let accounts = Arc::new(AccountService::new(repos.clone(), recovery.clone()));
        app.state(Auth {
            sessions: SessionService::new(repos.clone()),
            api_tokens: ApiTokenService::new(repos.clone()),
            linker: OAuthLinker::new(repos, accounts.clone()),
            accounts,
            recovery,
            providers: OAuthProviders::new(&services.config),
        })
    }
}
