//! Assigning names and reconciling, with the real Cloudflare client against a local mock of its API.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use base64::Engine;
use serde_json::{Value, json};
use voltrs::Result;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::{DomainService, ServerDirectory, Stores, Target};
use crate::clouds::application::Sealer;
use crate::domains::domain::{
    DnsProvider, DnsProviderKind, DnsZone, DomainStatus, ProviderFactory, ServerDomain, ServerDomainRepository,
    ZoneRepository,
};
use crate::domains::infrastructure::cloudflare::Cloudflare;
use crate::servers::domain::PublicAddress;

const ZONE: &str = "0a1b2c";
const RECORDS: &str = "/zones/0a1b2c/dns_records";

#[derive(Default)]
struct Memory {
    zones: Mutex<Vec<DnsZone>>,
    domains: Mutex<Vec<ServerDomain>>,
}

#[async_trait]
impl ZoneRepository for Memory {
    async fn insert(&self, zone: &DnsZone) -> Result<()> {
        self.zones.lock().unwrap().push(zone.clone());
        Ok(())
    }
    async fn get(&self, id: &str) -> Result<Option<DnsZone>> {
        Ok(self.zones.lock().unwrap().iter().find(|zone| zone.id == id).cloned())
    }
    async fn list(&self, owner_id: &str) -> Result<Vec<DnsZone>> {
        Ok(self.zones.lock().unwrap().iter().filter(|zone| zone.owner_id == owner_id).cloned().collect())
    }
    async fn delete(&self, id: &str) -> Result<()> {
        self.zones.lock().unwrap().retain(|zone| zone.id != id);
        Ok(())
    }
}

#[async_trait]
impl ServerDomainRepository for Memory {
    async fn get(&self, server_id: &str) -> Result<Option<ServerDomain>> {
        Ok(self.domains.lock().unwrap().iter().find(|domain| domain.server_id == server_id).cloned())
    }
    async fn save(&self, domain: &ServerDomain) -> Result<()> {
        let mut domains = self.domains.lock().unwrap();
        domains.retain(|old| old.server_id != domain.server_id);
        domains.push(domain.clone());
        Ok(())
    }
    async fn delete(&self, server_id: &str) -> Result<()> {
        self.domains.lock().unwrap().retain(|domain| domain.server_id != server_id);
        Ok(())
    }
    async fn all(&self) -> Result<Vec<ServerDomain>> {
        Ok(self.domains.lock().unwrap().clone())
    }
    async fn using(&self, zone_id: &str) -> Result<Vec<ServerDomain>> {
        Ok(self.domains.lock().unwrap().iter().filter(|domain| domain.zone_id == zone_id).cloned().collect())
    }
    async fn by_name(&self, zone_id: &str, name: &str) -> Result<Option<ServerDomain>> {
        let domains = self.domains.lock().unwrap();
        Ok(domains.iter().find(|domain| domain.zone_id == zone_id && domain.name == name).cloned())
    }
}

/// One server, whose address the test moves or which it deletes.
struct Directory(Mutex<Option<Target>>);

#[async_trait]
impl ServerDirectory for Directory {
    async fn target(&self, _: &str) -> Result<Option<Target>> {
        Ok(self.0.lock().unwrap().clone())
    }
}

struct Mocked(String);

impl ProviderFactory for Mocked {
    fn open(&self, _: DnsProviderKind, token: &str) -> Box<dyn DnsProvider> {
        Box::new(Cloudflare::new(reqwest::Client::new(), &self.0, token))
    }
}

fn target(ip: &str) -> Target {
    Target {
        owner_id: "owner".into(),
        address: Some(PublicAddress { host: Some(ip.into()), port: 25565, bridged: false }),
        services: vec!["_minecraft._tcp".into()],
    }
}

/// A service with one connected zone, `example.com`, and a server at `ip`.
async fn service(api: &MockServer, ip: &str) -> (DomainService, Arc<Directory>) {
    let memory = Arc::new(Memory::default());
    let key = base64::engine::general_purpose::STANDARD.encode([3u8; 32]);
    let sealer = Sealer::load(Some(&key), std::path::Path::new("unused")).unwrap();
    let zone = DnsZone {
        id: "z1".into(),
        owner_id: "owner".into(),
        provider: DnsProviderKind::Cloudflare,
        name: "example.com".into(),
        zone_id: ZONE.into(),
        sealed_token: sealer.seal("token").unwrap(),
        created_at: 0,
    };
    memory.zones.lock().unwrap().push(zone);
    let stores = Stores { zones: memory.clone(), domains: memory };
    let service = DomainService::new(stores, sealer, Arc::new(Mocked(api.uri())));
    let directory = Arc::new(Directory(Mutex::new(Some(target(ip)))));
    service.attach(directory.clone());
    (service, directory)
}

fn ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "success": true, "errors": [], "result": result }))
}

async fn listing(api: &MockServer, name: &str, records: Value) {
    Mock::given(method("GET"))
        .and(path(RECORDS))
        .and(query_param("name", name))
        .respond_with(ok(records))
        .mount(api)
        .await;
}

fn a_record(id: &str, ip: &str, comment: &str) -> Value {
    json!({ "id": id, "type": "A", "name": "smp.example.com", "content": ip, "ttl": 60, "proxied": false, "comment": comment })
}

#[tokio::test]
async fn a_new_name_gets_an_a_and_an_srv_record() {
    let api = MockServer::start().await;
    listing(&api, "smp.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.smp.example.com", json!([])).await;
    Mock::given(method("POST")).and(path(RECORDS)).respond_with(ok(json!({ "id": "new" }))).expect(2).mount(&api).await;
    let (service, _) = service(&api, "8.8.4.4").await;

    let domain = service.assign("srv-1", "z1", "SMP").await.unwrap();
    assert_eq!(domain.status, DomainStatus::Applied);
    assert_eq!(domain.applied_address.as_deref(), Some("8.8.4.4:25565"));
    assert_eq!(domain.record_ids, vec!["new", "new"]);
}

#[tokio::test]
async fn a_name_that_exists_unmanaged_is_refused_without_changes() {
    let api = MockServer::start().await;
    listing(&api, "smp.example.com", json!([a_record("site", "1.1.1.1", "")])).await;
    listing(&api, "_minecraft._tcp.smp.example.com", json!([])).await;
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "x" }))).expect(0).mount(&api).await;
    let (service, _) = service(&api, "8.8.4.4").await;

    let error = service.assign("srv-1", "z1", "smp").await.unwrap_err();
    assert!(format!("{error:?}").contains("smp.example.com"), "{error:?}");
    assert!(service.assignment("srv-1").await.unwrap().is_none());
}

#[tokio::test]
async fn a_moved_server_updates_its_address_and_a_deleted_one_loses_its_records() {
    let api = MockServer::start().await;
    let ours = "managed by Demand srv-1";
    listing(&api, "smp.example.com", json!([a_record("reca", "8.8.4.4", ours)])).await;
    let srv = json!({ "id": "recs", "type": "SRV", "name": "_minecraft._tcp.smp.example.com", "ttl": 60,
        "data": { "priority": 0, "weight": 5, "port": 25565, "target": "smp.example.com" }, "comment": ours });
    listing(&api, "_minecraft._tcp.smp.example.com", json!([srv])).await;
    Mock::given(method("GET")).and(path(format!("{RECORDS}/recs"))).respond_with(ok(srv.clone())).mount(&api).await;
    Mock::given(method("GET"))
        .and(path(format!("{RECORDS}/reca")))
        .respond_with(ok(a_record("reca", "1.0.0.1", ours)))
        .mount(&api)
        .await;
    Mock::given(method("PUT"))
        .and(path(format!("{RECORDS}/reca")))
        .respond_with(ok(json!({})))
        .expect(1)
        .mount(&api)
        .await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(2).mount(&api).await;
    let (service, directory) = service(&api, "8.8.4.4").await;
    let domain = service.assign("srv-1", "z1", "smp").await.unwrap();
    assert_eq!(domain.record_ids, vec!["reca", "recs"]);

    // An unchanged address costs no API call; a new one updates the A record only.
    service.reconcile_all(false).await.unwrap();
    *directory.0.lock().unwrap() = Some(target("1.0.0.1"));
    service.reconcile_all(false).await.unwrap();
    let domain = service.assignment("srv-1").await.unwrap().unwrap().0;
    assert_eq!(domain.applied_address.as_deref(), Some("1.0.0.1:25565"), "{:?}", domain.message);

    *directory.0.lock().unwrap() = None;
    service.reconcile_all(false).await.unwrap();
    assert!(service.assignment("srv-1").await.unwrap().is_none());
}
