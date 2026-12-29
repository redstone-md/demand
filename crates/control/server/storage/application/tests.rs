//! Demand storage and recovery kits through the service, over in-memory stores.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use voltrs::Result;

use super::{KitServer, PolicyDraft, StorageService, Stores, TargetDraft};
use crate::access::domain::Actor;
use crate::auth::domain::{Role, User};
use crate::clouds::application::Sealer;
use crate::storage::config::ManagedBucket;
use demand_protocol::v1::backup_repository;

use crate::storage::domain::{
    BackupCheck, BackupPolicy, CheckRepository, PolicyRepository, StorageKind, StorageTarget, TargetRepository,
    TargetSettings, UsageRepository,
};
use crate::storage::oauth::{DriveApp, DriveApps};

#[derive(Default)]
struct Memory {
    targets: Mutex<HashMap<String, StorageTarget>>,
    policies: Mutex<HashMap<String, BackupPolicy>>,
    usage: Mutex<HashMap<(String, String), u64>>,
    saved: Mutex<HashSet<String>>,
    checks: Mutex<Vec<BackupCheck>>,
}

#[async_trait]
impl TargetRepository for Memory {
    async fn insert(&self, target: &StorageTarget) -> Result<()> {
        self.targets.lock().unwrap().insert(target.id.clone(), target.clone());
        Ok(())
    }
    async fn get(&self, id: &str) -> Result<Option<StorageTarget>> {
        Ok(self.targets.lock().unwrap().get(id).cloned())
    }
    async fn list(&self, owner_id: &str) -> Result<Vec<StorageTarget>> {
        Ok(self.targets.lock().unwrap().values().filter(|t| t.owner_id == owner_id).cloned().collect())
    }
    async fn delete(&self, id: &str) -> Result<()> {
        self.targets.lock().unwrap().remove(id);
        Ok(())
    }
    async fn set_secret(&self, id: &str, sealed_secret: &str) -> Result<()> {
        if let Some(target) = self.targets.lock().unwrap().get_mut(id) {
            target.sealed_secret = Some(sealed_secret.to_owned());
        }
        Ok(())
    }
}

#[async_trait]
impl PolicyRepository for Memory {
    async fn get(&self, server_id: &str) -> Result<Option<BackupPolicy>> {
        Ok(self.policies.lock().unwrap().get(server_id).cloned())
    }
    async fn save(&self, policy: &BackupPolicy) -> Result<()> {
        self.policies.lock().unwrap().insert(policy.server_id.clone(), policy.clone());
        Ok(())
    }
    async fn saved(&self, server_id: &str) -> Result<bool> {
        Ok(self.saved.lock().unwrap().contains(server_id))
    }
    async fn set_saved(&self, server_id: &str, saved: bool) -> Result<()> {
        let mut all = self.saved.lock().unwrap();
        if saved {
            all.insert(server_id.to_owned())
        } else {
            all.remove(server_id)
        };
        Ok(())
    }
    async fn delete(&self, server_id: &str) -> Result<()> {
        self.policies.lock().unwrap().remove(server_id);
        Ok(())
    }
    async fn count_using(&self, target_id: &str) -> Result<u64> {
        Ok(self.using(target_id).await?.len() as u64)
    }
    async fn active(&self) -> Result<Vec<BackupPolicy>> {
        Ok(self.policies.lock().unwrap().values().filter(|p| p.target_id.is_some()).cloned().collect())
    }
    async fn using(&self, target_id: &str) -> Result<Vec<BackupPolicy>> {
        let policies = self.policies.lock().unwrap();
        Ok(policies.values().filter(|p| p.target_id.as_deref() == Some(target_id)).cloned().collect())
    }
}

#[async_trait]
impl UsageRepository for Memory {
    async fn record(&self, target_id: &str, server_id: &str, bytes: u64) -> Result<()> {
        self.usage.lock().unwrap().insert((target_id.into(), server_id.into()), bytes);
        Ok(())
    }
    async fn total(&self, target_id: &str) -> Result<u64> {
        Ok(self.usage.lock().unwrap().iter().filter(|((t, _), _)| t == target_id).map(|(_, b)| b).sum())
    }
    async fn of(&self, target_id: &str, server_id: &str) -> Result<Option<u64>> {
        Ok(self.usage.lock().unwrap().get(&(target_id.into(), server_id.into())).copied())
    }
    async fn forget(&self, server_id: &str) -> Result<()> {
        self.usage.lock().unwrap().retain(|(_, s), _| s != server_id);
        Ok(())
    }
}

#[async_trait]
impl CheckRepository for Memory {
    async fn save(&self, check: &BackupCheck) -> Result<()> {
        self.checks.lock().unwrap().insert(0, check.clone());
        Ok(())
    }
    async fn of_server(&self, server_id: &str) -> Result<Vec<BackupCheck>> {
        Ok(self.checks.lock().unwrap().iter().filter(|check| check.server_id == server_id).cloned().collect())
    }
    async fn all(&self) -> Result<Vec<BackupCheck>> {
        Ok(self.checks.lock().unwrap().clone())
    }
    async fn retain(&self, server_id: &str, snapshots: &[String]) -> Result<()> {
        self.checks.lock().unwrap().retain(|c| c.server_id != server_id || snapshots.contains(&c.snapshot_id));
        Ok(())
    }
    async fn forget(&self, server_id: &str) -> Result<()> {
        self.checks.lock().unwrap().retain(|check| check.server_id != server_id);
        Ok(())
    }
}

fn service(managed: Option<ManagedBucket>) -> (Arc<StorageService>, Arc<Memory>) {
    let memory = Arc::new(Memory::default());
    let stores =
        Stores { targets: memory.clone(), policies: memory.clone(), usage: memory.clone(), checks: memory.clone() };
    let key = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
    let sealer = Sealer::load(Some(key), std::path::Path::new("unused")).expect("a valid key");
    let drives = DriveApps::new(Vec::new(), "http://localhost");
    (StorageService::with_drives(stores, sealer, drives, managed), memory)
}

fn owner() -> User {
    User {
        id: "account".into(),
        name: "Owner".into(),
        email: "owner@example.com".into(),
        email_verified: true,
        image: None,
        role: Role::Member,
        created_at: 0,
    }
}

fn server(id: &str) -> super::BackupServer {
    super::BackupServer { id: id.into(), owner_id: "account".into(), machine_id: None }
}

fn bucket() -> ManagedBucket {
    ManagedBucket {
        endpoint: "http://127.0.0.1:9100".into(),
        region: String::new(),
        bucket: "demand".into(),
        access_key_id: "operator".into(),
        secret_access_key: "operator-secret".into(),
        role_arn: "arn:aws:iam::000000000000:role/demand-storage".into(),
        quota_bytes: 100,
    }
}

#[tokio::test]
async fn demand_storage_is_offered_to_every_account_and_refuses_backups_once_full() {
    let (storage, memory) = service(Some(bucket()));
    let targets = storage.targets("account").await.unwrap();
    let managed = targets.first().filter(|t| t.kind == StorageKind::Managed).expect("Demand storage comes first");
    assert!(storage.ensure_room(managed, &server("server")).await.is_ok());

    memory.record(&managed.id, "server", 100).await.unwrap();
    let error = storage.ensure_room(managed, &server("server")).await.unwrap_err();
    assert!(error.message().contains("connect your own cloud"));
    assert!(storage.remove_target(&Actor::new(owner(), Vec::new()), &managed.id).await.is_err());

    let (self_hosted, _) = service(None);
    assert!(self_hosted.targets("account").await.unwrap().is_empty());
}

#[tokio::test]
async fn running_backups_hold_their_estimate_in_demand_storage_until_they_end() {
    let (storage, _) = service(Some(bucket()));
    let managed = storage.targets("account").await.unwrap().remove(0);
    let snapshot =
        super::SnapshotView { id: "s".into(), time: 0, files: 1, bytes: 60, added_bytes: 60, after_crash: false };
    for id in ["a", "b"] {
        storage.snapshots.lists.insert(id.into(), vec![snapshot.clone()]);
    }
    let first = storage.ensure_room(&managed, &server("a")).await.unwrap();
    assert!(storage.ensure_room(&managed, &server("b")).await.is_err(), "60 + 60 bytes exceed the 100 byte quota");
    drop(first);
    assert!(storage.ensure_room(&managed, &server("b")).await.is_ok());
}

#[tokio::test]
async fn a_recovery_kit_holds_repository_passwords_and_no_storage_secret() {
    let (storage, _) = service(None);
    let draft = TargetDraft {
        kind: "s3".into(),
        name: "R2".into(),
        bucket: "games".into(),
        prefix: "demand".into(),
        access_key_id: "key".into(),
        secret: "s3-secret".into(),
        ..TargetDraft::default()
    };
    let target = storage.add_target(&owner(), draft).await.unwrap();
    let server = super::BackupServer { id: "s1".into(), owner_id: "account".into(), machine_id: None };
    let policy = PolicyDraft { target_id: target.id.clone(), keep_snapshots: String::new(), after_stop: true };
    storage.save_policy(&server, policy).await.unwrap();

    let servers = [KitServer { id: "s1".into(), name: "Survival".into() }];
    let kit = serde_json::to_string(&storage.recovery_kit(&target, &servers).await.unwrap()).unwrap();
    let password = storage.password("s1").await.unwrap();
    assert!(kit.contains(&password) && kit.contains("\"repository\":\"demand/s1\""));
    assert!(!kit.contains("s3-secret") && !kit.contains("accessKey"));
}

#[tokio::test]
async fn a_release_backup_to_a_drive_gets_a_freshly_refreshed_token() {
    let (url, endpoint) = crate::storage::oauth::tests::token_endpoint(vec![
        r#"{"access_token":"fresh","token_type":"bearer","expires_in":3600}"#,
    ])
    .await;
    let credentials = crate::config::OAuthCredentials { client_id: "app".into(), client_secret: "shh".into() };
    let app = DriveApp { token_url: url, ..DriveApp::new(StorageKind::Gdrive, credentials) };
    let memory = Arc::new(Memory::default());
    let stores =
        Stores { targets: memory.clone(), policies: memory.clone(), usage: memory.clone(), checks: memory.clone() };
    let sealer =
        Sealer::load(Some("AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="), std::path::Path::new("unused")).unwrap();
    let storage = StorageService::with_drives(stores, sealer, DriveApps::new(vec![app], "http://localhost"), None);
    let target = StorageTarget {
        id: "drive".into(),
        owner_id: "account".into(),
        name: "Google Drive".into(),
        kind: StorageKind::Gdrive,
        settings: TargetSettings { prefix: "Demand".into(), ..TargetSettings::default() },
        sealed_secret: Some(storage.sealer.seal("lasting").unwrap()),
        created_at: 0,
    };
    // Ten minutes left would not outlive the snapshot before a release, so a new token is fetched.
    memory.targets.lock().unwrap().insert(target.id.clone(), target.clone());
    // The caller's copy predates a rotation another job stored; the stored secret is the one that works.
    let target = StorageTarget { sealed_secret: Some(storage.sealer.seal("rotated-away").unwrap()), ..target };
    let soon = std::time::Instant::now() + std::time::Duration::from_secs(600);
    storage.access.cache.insert(target.id.clone(), ("stale".into(), soon));

    let repository = storage.repository(&target, "s1", "password".into()).await.unwrap();
    let Some(backup_repository::Location::Oauth(location)) = repository.location else { panic!("a drive location") };
    assert_eq!((location.access_token.as_str(), location.root.as_str()), ("fresh", "Demand/s1"));
    let bodies = endpoint.await.unwrap();
    assert!(bodies[0].contains("grant_type=refresh_token") && bodies[0].contains("refresh_token=lasting"));
}

#[tokio::test]
async fn a_change_during_a_snapshot_leaves_the_server_unsaved() {
    let (service, memory) = service(None);
    let before = service.changes.count("s");
    service.matches_latest("s", before).await.unwrap();
    assert!(memory.saved("s").await.unwrap() && service.holds_all("s").await);
    service.changed("s");
    assert!(!service.holds_all("s").await, "known before the mark is written");
    service.matches_latest("s", before).await.unwrap();
    // The change is noted from a task of its own.
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    assert!(!memory.saved("s").await.unwrap());
}
