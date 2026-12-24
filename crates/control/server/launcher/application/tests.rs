//! Accounts of players through the real service, over a fresh SQLite file.

use std::sync::Arc;

use super::{LauncherService, NewInvite};
use crate::app::Services;
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::launcher::domain::TokenKind;
use crate::launcher::infrastructure::{Store, records};
use crate::mail::Mailer;

const PASSWORD: &str = "correct horse";

struct World {
    launcher: Arc<LauncherService>,
    _dir: tempfile::TempDir,
}

/// An instance somebody has set up.
async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::connect(&format!("sqlite://{}?mode=rwc", dir.path().join("demand.db").display())).await.unwrap();
    db.prepare().await.unwrap();
    let config = Config::from_env().unwrap();
    let mailer = Mailer::new(&config).unwrap();
    let services = Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer };
    let accounts = crate::auth::accounts(&services);
    let setup = crate::setup::service(&services);
    let link = setup.link().await.unwrap().unwrap();
    let founder = accounts.clone();
    setup
        .found(link.split("code=").nth(1).unwrap(), |mark| async move {
            founder.register_founder(mark, "Ada", "ada@example.com", PASSWORD.into()).await
        })
        .await
        .unwrap();
    let store = Store::new(dir.path().join("launcher"));
    let launcher = LauncherService::new(accounts, records(&services), store, "https://play.example.com".into());
    World { launcher, _dir: dir }
}

impl World {
    async fn code(&self, name: Option<&str>, uses: u32) -> String {
        let new = NewInvite { name: name.map(str::to_owned), uses, days: 7 };
        self.launcher.invite(new).await.unwrap().code
    }

    async fn join(&self, name: &str, code: &str) -> Result<String, String> {
        let made = self.launcher.register(name, PASSWORD.into(), code).await;
        made.map(|(_, token)| token).map_err(|error| error.message().to_owned())
    }
}

#[tokio::test]
async fn a_code_makes_as_many_accounts_as_it_was_made_for() {
    let world = world().await;
    let code = world.code(None, 2).await;
    assert!(world.join("Steve", "AAAA-AAAA-AAAA").await.is_err());
    world.join("Steve", &code.to_lowercase()).await.unwrap();
    // The game writes `steve` and `Steve` to different inventories, so both are one name here.
    assert!(world.join("steve", &code).await.is_err());
    world.join("Alex", &code).await.unwrap();
    assert!(world.join("Zoe", &code).await.is_err());
}

#[tokio::test]
async fn a_name_with_a_code_of_its_own_waits_for_that_code() {
    let world = world().await;
    let open = world.code(None, 5).await;
    let own = world.code(Some("Notch"), 1).await;
    assert!(world.join("notch", &open).await.is_err());
    assert!(world.join("Steve", &own).await.is_err());
    world.join("notch", &own).await.unwrap();
    // Spelled as the owner wrote it: the id, and with it the inventory, depends on the capitals.
    assert_eq!(world.launcher.players().await.unwrap()[0].name, "Notch");
}

#[tokio::test]
async fn a_server_lets_in_only_who_announced_the_join_under_their_own_name() {
    let world = world().await;
    let code = world.code(None, 1).await;
    world.join("Steve", &code).await.unwrap();
    let steve = world.launcher.verify("steve", PASSWORD.into()).await.unwrap();
    world.launcher.announce("hash", &steve);
    assert!(world.launcher.joined("hash", "Notch").await.unwrap().is_none());
    assert!(world.launcher.joined("other", "Steve").await.unwrap().is_none());
    assert!(world.launcher.joined("hash", "Steve").await.unwrap().is_some());

    world.launcher.block(&steve.id, true).await.unwrap();
    assert!(world.launcher.joined("hash", "Steve").await.unwrap().is_none());
    assert!(world.launcher.verify("Steve", PASSWORD.into()).await.is_err());
}

#[tokio::test]
async fn a_new_password_ends_the_other_sessions() {
    let world = world().await;
    let code = world.code(None, 1).await;
    let first = world.join("Steve", &code).await.unwrap();
    let (player, second) = world.launcher.sign_in("Steve", PASSWORD.into()).await.unwrap();
    let open = async |token: &str| world.launcher.signed_in(token, TokenKind::Launcher).await.unwrap().is_some();

    world.launcher.change_password(&second, PASSWORD.into(), "battery staple".into()).await.unwrap();
    assert!(!open(&first).await && open(&second).await);

    let (_, reset) = world.launcher.reset_code(&player.id).await.unwrap();
    assert!(world.launcher.reset("Steve", "AAAA-AAAA-AAAA", "new password".into()).await.is_err());
    world.launcher.reset("Steve", &reset, "new password".into()).await.unwrap();
    assert!(!open(&second).await);
    assert!(world.launcher.reset("Steve", &reset, "once again".into()).await.is_err());
}
