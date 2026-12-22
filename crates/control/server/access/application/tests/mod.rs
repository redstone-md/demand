//! Access through the real services, over a fresh SQLite file with every module's migrations.

mod invites;
mod limits;
mod members;

use std::sync::Arc;

use super::{AccessService, IssuedInvite};
use crate::access::Access;
use crate::access::domain::{Actor, Capability, Preset, Rights, Scope};
use crate::access::infrastructure::Stores;
use crate::app::Services;
use crate::auth::application::{AccountService, NewAccount};
use crate::auth::domain::{Founder, User};
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::{Lang, Mailer};

/// A Demand with its own database.
struct World {
    access: Arc<AccessService>,
    accounts: Arc<AccountService>,
    stores: Stores,
    path: std::path::PathBuf,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

impl World {
    async fn new() -> Self {
        let path = std::env::temp_dir().join(format!("demand-access-{}.db", uuid::Uuid::new_v4().simple()));
        let db = Database::connect(&format!("sqlite://{}?mode=rwc", path.display())).await.unwrap();
        db.prepare().await.unwrap();
        let config = Config::from_env().unwrap();
        let mailer = Mailer::new(&config).unwrap();
        let services = Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer };
        let (access, accounts) = (Access::new(&services).service, crate::auth::accounts(&services));
        Self { access, accounts, stores: Stores::new(&services), path }
    }

    /// A signed-up account; the first one made is the instance admin.
    async fn user(&self, name: &str) -> User {
        let email = format!("{}@example.com", name.to_lowercase());
        self.account(name, &email, true).await
    }

    async fn account(&self, name: &str, email: &str, verified: bool) -> User {
        let account = NewAccount { name, email, verified, image: None, password: None };
        match self.accounts.count().await.unwrap() {
            0 => self.accounts.found(Founder::proven(), account).await.unwrap(),
            _ => self.accounts.create(account).await.unwrap(),
        }
    }

    /// The account as a request would see it now.
    async fn actor(&self, user: &User) -> Actor {
        let stored = self.accounts.find(&user.id).await.unwrap().unwrap();
        self.access.actor(stored).await.unwrap()
    }

    /// `by` invites `email` into `owner`'s team.
    async fn invite(&self, by: &User, owner: &User, email: &str, rights: Rights) -> voltrs::Result<IssuedInvite> {
        self.access.invite(&self.actor(by).await, owner, email, rights, Lang::En).await
    }

    /// `by` invites `member` into `owner`'s team and `member` accepts.
    async fn join(&self, by: &User, owner: &User, member: &User, preset: Preset) -> String {
        let issued = self.invite(by, owner, &member.email, preset_rights(preset)).await.unwrap();
        self.access.accept(token(&issued), member).await.unwrap().id
    }
}

fn preset_rights(preset: Preset) -> Rights {
    Rights { preset, capabilities: preset.capabilities().unwrap(), scope: Scope::All }
}

fn token(issued: &IssuedInvite) -> &str {
    issued.link.split("token=").nth(1).unwrap()
}

#[tokio::test]
async fn an_owner_keeps_full_access_to_their_own_resources() {
    let world = World::new().await;
    let _admin = world.user("Admin").await;
    let owner = world.user("Owner").await;
    let actor = world.actor(&owner).await;
    for capability in Capability::ALL {
        assert!(actor.can(&owner.id, capability, Some("any-server")), "{capability:?}");
    }
}

#[tokio::test]
async fn a_player_reaches_only_power_on_the_servers_in_scope() {
    let world = World::new().await;
    let owner = world.user("Owner").await;
    let player = world.user("Player").await;
    let rights = Rights {
        preset: Preset::Player,
        capabilities: Preset::Player.capabilities().unwrap(),
        scope: Scope::Servers { ids: vec!["s1".into()] },
    };
    let issued = world.invite(&owner, &owner, &player.email, rights).await.unwrap();
    world.access.accept(token(&issued), &player).await.unwrap();
    let actor = world.actor(&player).await;
    assert!(actor.can(&owner.id, Capability::ServerPower, Some("s1")));
    let console = actor.require(&owner.id, Capability::ServerConsole, Some("s1")).unwrap_err();
    assert_eq!(console.status(), voltrs::StatusCode::FORBIDDEN);
    let settings = actor.require(&owner.id, Capability::ServerSettings, Some("s1")).unwrap_err();
    assert_eq!(settings.status(), voltrs::StatusCode::FORBIDDEN);
    let outside = actor.require(&owner.id, Capability::ServerView, Some("s2")).unwrap_err();
    assert_eq!(outside.status(), voltrs::StatusCode::NOT_FOUND);
}
