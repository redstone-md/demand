//! Notifications against local fakes of Telegram and Discord, over a real SQLite store.

mod sending;
mod setup;
mod watching;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use sea_orm::DatabaseConnection;
use sea_orm_migration::SchemaManager;
use serde_json::{Value, json};
use voltrs::Result;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{Credits, NotificationService, Subject, Timing, World};
use crate::clouds::application::Sealer;
use crate::machines::domain::RunPhase;
use crate::notifications::domain::{Channel, EventKind, Preferences};
use crate::notifications::infrastructure::{Discord, SqlNotifications, Telegram, migrations};

const OWNER: &str = "owner";
const TOKEN: &str = "123456789:AAE-secret_token_of_the_bot_000000";
const WEBHOOK_PATH: &str = "/api/webhooks/123456789012345678/webhook-secret-0123456789";

/// A world with one server and one machine, whose names try to be more than names.
#[derive(Default)]
struct Fake {
    phases: Mutex<HashMap<String, RunPhase>>,
}

#[async_trait]
impl World for Fake {
    async fn server(&self, _id: &str) -> Result<Option<Subject>> {
        Ok(Some(Subject { owner_id: OWNER.into(), name: "<b>S&P</b> @everyone **1**".into() }))
    }
    async fn machine(&self, _id: &str) -> Result<Option<Subject>> {
        Ok(Some(Subject { owner_id: OWNER.into(), name: "Home PC".into() }))
    }
    async fn is_cloud(&self, _machine_id: &str) -> Result<bool> {
        Ok(false)
    }
    fn phase(&self, _machine_id: &str, server_id: &str) -> Option<RunPhase> {
        self.phases.lock().unwrap().get(server_id).copied()
    }
    async fn credits(&self, _owner_id: &str) -> Result<Vec<Credits>> {
        Ok(Vec::new())
    }
}

struct Bench {
    api: MockServer,
    world: Arc<Fake>,
    service: Arc<NotificationService>,
    db: DatabaseConnection,
}

impl Bench {
    async fn new() -> Self {
        let api = MockServer::start().await;
        let base = api.uri();
        Self::at(api, &base).await
    }

    /// With both services expected at `base`, where nobody may be listening.
    async fn at(api: MockServer, base: &str) -> Self {
        let mut options = sea_orm::ConnectOptions::new("sqlite::memory:");
        options.max_connections(1);
        let db = sea_orm::Database::connect(options).await.unwrap();
        for migration in migrations() {
            migration.up(&SchemaManager::new(&db)).await.unwrap();
        }
        let sealer = Sealer::load(Some(&STANDARD.encode([7u8; 32])), "unused".as_ref()).unwrap();
        let service = NotificationService::new(
            Arc::new(SqlNotifications::new(db.clone())),
            Some(sealer),
            (Telegram::new(Some(base)), Discord::new(Some(base))),
            "https://demand.example".into(),
            Timing { grace: Duration::from_millis(300), retries: vec![Duration::from_millis(50); 3] },
        );
        let world = Arc::new(Fake::default());
        service.attach(world.clone());
        Self { api, world, service, db }
    }

    /// Answers every `verb` at `at` with `answer`, unless a mock mounted later or with a limit does.
    async fn on(&self, verb: &str, at: &str, answer: ResponseTemplate) {
        Mock::given(method(verb)).and(path(at)).respond_with(answer).with_priority(9).mount(&self.api).await;
    }

    /// A Discord channel that works; its first message is already forgotten.
    async fn discord(&self) -> Channel {
        self.on("GET", WEBHOOK_PATH, ResponseTemplate::new(200).set_body_json(json!({ "name": "Friends" }))).await;
        self.on("POST", WEBHOOK_PATH, ResponseTemplate::new(200).set_body_json(json!({ "id": "1" }))).await;
        let url = format!("https://discord.com{WEBHOOK_PATH}");
        let channel = self.service.add_discord(OWNER, &url, Default::default()).await.unwrap();
        self.service.list(OWNER).await.unwrap().into_iter().find(|known| known.id == channel.id).unwrap()
    }

    async fn want(&self, channel: &Channel, kinds: &[EventKind]) {
        let choices = EventKind::ALL.map(|kind| (kind.code().to_owned(), kinds.contains(&kind)));
        let preferences = Preferences { choices: choices.into(), ..channel.preferences.clone() };
        self.service.save(OWNER, &channel.id, preferences).await.unwrap();
    }

    /// The bodies sent to `at`, without a channel's first message: waits for `count`, then for more that should
    /// not come.
    async fn sent(&self, at: &str, count: usize) -> Vec<Value> {
        for _ in 0..200 {
            if self.bodies(at).await.len() >= count {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        tokio::time::sleep(Duration::from_millis(150)).await;
        self.bodies(at).await
    }

    async fn bodies(&self, at: &str) -> Vec<Value> {
        let requests = self.api.received_requests().await.unwrap();
        let posts = requests.iter().filter(|request| request.method.as_str() == "POST" && request.url.path() == at);
        let bodies = posts.map(|request| request.body_json::<Value>().unwrap());
        bodies.filter(|body| !body.to_string().contains("Test from Demand")).collect()
    }
}
