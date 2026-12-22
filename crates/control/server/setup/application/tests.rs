//! The first account through the real services, over a fresh SQLite file.

use std::sync::Arc;

use super::{SetupService, WRONG_CODE};
use crate::app::Services;
use crate::auth::application::NewAccount;
use crate::auth::domain::Role;
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;
use crate::setup::domain::{NOBODY, SetupStep};

async fn instance() -> (Services, std::path::PathBuf) {
    let path = std::env::temp_dir().join(format!("demand-setup-{}.db", uuid::Uuid::new_v4().simple()));
    let db = Database::connect(&format!("sqlite://{}?mode=rwc", path.display())).await.unwrap();
    db.prepare().await.unwrap();
    let config = Config::from_env().unwrap();
    let mailer = Mailer::new(&config).unwrap();
    (Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer }, path)
}

async fn found(
    setup: &Arc<SetupService>,
    services: &Services,
    code: &str,
) -> voltrs::Result<crate::auth::domain::User> {
    let accounts = crate::auth::accounts(services);
    setup
        .found(code, |founder| async move {
            accounts.register_founder(founder, "Ada", "ada@example.com", "correct horse".into()).await
        })
        .await
}

#[tokio::test]
async fn only_the_code_makes_the_first_account_and_it_works_once() {
    let (services, path) = instance().await;
    let setup = crate::setup::service(&services);
    let accounts = crate::auth::accounts(&services);
    let link = setup.link().await.unwrap().unwrap();
    // Every start and the installer show the same link.
    assert_eq!(setup.link().await.unwrap().unwrap(), link);
    let code = link.split("code=").nth(1).unwrap();

    let refused = found(&setup, &services, "AAAA-AAAA-AAAA-AAAA").await.unwrap_err();
    assert_eq!(refused.message(), WRONG_CODE);
    let stranger = NewAccount { name: "Eve", email: "eve@example.com", verified: true, image: None, password: None };
    assert!(accounts.create(stranger).await.is_err());
    assert!(!accounts.may_register().await.unwrap());
    assert!(setup.waits().await.unwrap());

    let ada = found(&setup, &services, code).await.unwrap();
    assert_eq!(ada.role, Role::Admin);
    assert!(setup.link().await.unwrap().is_none());
    assert!(found(&setup, &services, code).await.is_err());

    setup.go_to(&ada.id, SetupStep::Backups).await.unwrap();
    assert_eq!(setup.progress(&ada.id).await.unwrap(), Some(SetupStep::Backups));
    assert_eq!(setup.progress("someone else").await.unwrap(), None);
    setup.finish(&ada.id).await.unwrap();
    assert_eq!(setup.progress(&ada.id).await.unwrap(), None);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn a_mistake_in_the_account_form_does_not_use_the_code_up() {
    let (services, path) = instance().await;
    let setup = crate::setup::service(&services);
    let accounts = crate::auth::accounts(&services);
    let link = setup.link().await.unwrap().unwrap();
    let code = link.split("code=").nth(1).unwrap();
    let short = setup.found(code, |founder| accounts.register_founder(founder, "Ada", "ada@example.com", "a".into()));
    assert!(short.await.is_err());
    assert!(found(&setup, &services, code).await.is_ok());
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn a_machine_joined_before_the_account_goes_to_whoever_makes_it() {
    let (services, path) = instance().await;
    let setup = crate::setup::service(&services);
    let machines = crate::machines::service(&services);
    setup.set_machines(machines.clone());
    assert_eq!(setup.machine_owner().await.unwrap(), NOBODY);
    let token = machines.issue(NOBODY, "home").await.unwrap().token;
    let link = setup.link().await.unwrap().unwrap();
    let ada = found(&setup, &services, link.split("code=").nth(1).unwrap()).await.unwrap();
    assert_eq!(setup.machine_owner().await.unwrap(), ada.id);
    let actor = crate::access::domain::Actor::new(ada, Vec::new());
    assert!(machines.revoke_token(&actor, &token.id).await.is_ok());
    let _ = std::fs::remove_file(path);
}
