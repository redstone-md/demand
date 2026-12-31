//! Lists of servers over a fresh SQLite file with every module's migrations.

use super::*;
use crate::access::domain::{Grant, Preset, Rights};
use crate::app::Services;
use crate::auth::domain::Role;
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;
use crate::servers::infrastructure;

fn user(id: &str, role: Role) -> User {
    let email = format!("{id}@example.com");
    User { id: id.into(), name: id.into(), email, email_verified: true, image: None, role, created_at: 0 }
}

fn server(id: &str, owner: &str) -> Server {
    Server {
        id: id.into(),
        owner_id: owner.into(),
        name: id.into(),
        egg_id: "egg".into(),
        egg_name: "Egg".into(),
        image: "image".into(),
        memory_mb: 1024,
        machine_id: Some("m".into()),
        auto_placed: false,
        auto_spot: false,
        auto_cloud: false,
        port: 25565,
        idle_after: 10,
        idle_policy: None,
        auto_restart: false,
        restore_pending: false,
        eula_accepted: false,
        variables: Vec::new(),
        state: ServerState::Archived,
        created_at: 0,
        updated_at: 0,
    }
}

async fn reached(service: &ServerService, actor: Actor) -> Vec<String> {
    let mut ids: Vec<String> = service.reached(&actor).await.unwrap().into_iter().map(|server| server.id).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn an_admin_reaches_every_server_and_a_member_only_own_and_shared_ones() {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::connect(&format!("sqlite://{}?mode=rwc", dir.path().join("demand.db").display())).await.unwrap();
    db.prepare().await.unwrap();
    let config = Config::from_env().unwrap();
    let mailer = Mailer::new(&config).unwrap();
    let services = Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer };
    let service = ServerService::new(infrastructure::servers(&services));
    for (id, owner) in [("a1", "ada"), ("b1", "bob"), ("c1", "cyd"), ("c2", "cyd")] {
        service.servers.insert(&server(id, owner)).await.unwrap();
    }

    let shared = Rights {
        preset: Preset::Custom,
        capabilities: vec![Capability::ServerView],
        scope: Scope::Servers { ids: vec!["c2".into()] },
    };
    let grant = Grant {
        id: "g".into(),
        grantor_id: "cyd".into(),
        grantee_id: "bob".into(),
        invited_by: "cyd".into(),
        rights: shared,
        created_at: 0,
        updated_at: 0,
        last_seen_at: None,
    };
    assert_eq!(reached(&service, Actor::new(user("ada", Role::Admin), Vec::new())).await, ["a1", "b1", "c1", "c2"]);
    assert_eq!(reached(&service, Actor::new(user("bob", Role::Member), vec![grant])).await, ["b1", "c2"]);
}
