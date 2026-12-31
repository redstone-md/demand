//! Lists of servers over a fresh SQLite file with every module's migrations.

use super::*;
use crate::access::domain::{Grant, Preset, Rights};
use crate::app::Services;
use crate::auth::domain::Role;
use crate::cache::Cache;
use crate::config::Config;
use crate::db::Database;
use crate::mail::Mailer;
use crate::servers::domain::OwnPort;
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
        own_ports: Vec::new(),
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

async fn service(dir: &tempfile::TempDir) -> ServerService {
    let db = Database::connect(&format!("sqlite://{}?mode=rwc", dir.path().join("demand.db").display())).await.unwrap();
    db.prepare().await.unwrap();
    let config = Config::from_env().unwrap();
    let mailer = Mailer::new(&config).unwrap();
    let services = Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer };
    ServerService::new(infrastructure::servers(&services))
}

#[tokio::test]
async fn an_opened_port_is_published_until_it_is_closed_and_never_taken_twice() {
    let dir = tempfile::tempdir().unwrap();
    let service = service(&dir).await;
    let on_box = |id: &str, port| Server { machine_id: Some("box".into()), port, ..server(id, "ada") };
    let (smp, other) = (on_box("smp", 25565), on_box("other", 25566));
    service.servers.insert(&smp).await.unwrap();
    service.servers.insert(&other).await.unwrap();

    let smp = service.save_ports(service.with_port(&smp, "24454", " Voice  chat ").await.unwrap()).await.unwrap();
    let stored = service.find("smp").await.unwrap().unwrap();
    assert_eq!(stored.own_ports, [OwnPort { port: 24454, name: "Voice chat".into() }]);
    assert!(stored.extra_ports().contains(&24454));

    for (server, port) in [(&smp, "24454"), (&smp, "25565"), (&smp, "25566"), (&other, "24454"), (&smp, "80")] {
        assert!(service.with_port(server, port, "x").await.is_err(), "{port} on {}", server.id);
    }
    service.save_ports(service.without_port(&smp, 24454).unwrap()).await.unwrap();
    assert!(service.with_port(&other, "24454", "x").await.is_ok());
}

#[tokio::test]
async fn an_admin_reaches_every_server_and_a_member_only_own_and_shared_ones() {
    let dir = tempfile::tempdir().unwrap();
    let service = service(&dir).await;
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
