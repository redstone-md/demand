//! In-memory stores, a directory of servers and helpers for the domain service tests.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use base64::Engine;
use demand_protocol::v1::{CountryRanges, NameSet};
use serde_json::{Value, json};
use voltrs::Result;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::clouds::application::Sealer;
pub use crate::domains::application::Target;
use crate::domains::application::{DomainService, NameDraft, NameServers, ServerDirectory, Stores, Which};
use crate::domains::domain::{
    DnsProvider, DnsProviderKind, DnsZone, ProviderFactory, ServerDomain, ServerDomainRepository, ZoneRepository,
};
use crate::domains::infrastructure::cloudflare::Cloudflare;
use crate::servers::domain::PublicAddress;

pub const ZONE: &str = "0a1b2c";
pub const RECORDS: &str = "/zones/0a1b2c/dns_records";

#[derive(Default)]
pub struct Memory {
    pub zones: Mutex<Vec<DnsZone>>,
    pub domains: Mutex<Vec<ServerDomain>>,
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
    async fn set_token(&self, id: &str, sealed_token: &str) -> Result<()> {
        for zone in self.zones.lock().unwrap().iter_mut().filter(|zone| zone.id == id) {
            zone.sealed_token = sealed_token.to_owned();
        }
        Ok(())
    }
}

#[async_trait]
impl ServerDomainRepository for Memory {
    async fn get(&self, id: &str) -> Result<Option<ServerDomain>> {
        Ok(self.domains.lock().unwrap().iter().find(|domain| domain.id == id).cloned())
    }
    async fn of_server(&self, server_id: &str) -> Result<Vec<ServerDomain>> {
        Ok(self.domains.lock().unwrap().iter().filter(|domain| domain.server_id == server_id).cloned().collect())
    }
    async fn save(&self, domain: &ServerDomain) -> Result<()> {
        let mut domains = self.domains.lock().unwrap();
        // The unique index on zone and name.
        if domains.iter().any(|old| old.id != domain.id && old.zone_id == domain.zone_id && old.name == domain.name) {
            return Err(voltrs::Error::validation([("name", "Another server already uses this name.".to_owned())]));
        }
        domains.retain(|old| old.id != domain.id);
        domains.push(domain.clone());
        Ok(())
    }
    async fn delete(&self, id: &str) -> Result<()> {
        self.domains.lock().unwrap().retain(|domain| domain.id != id);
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

/// A server's first name.
pub fn first<'a>(zone_id: &'a str, name: &'a str) -> NameDraft<'a> {
    NameDraft { id: Which::First, zone_id, name, leads_to: None }
}

/// Servers by id, or `id/bridge` for a further bridge, which a test moves or deletes; a missing id is a deleted
/// server.
#[derive(Default)]
pub struct Directory(Mutex<HashMap<String, Target>>);

impl Directory {
    pub fn set(&self, server_id: &str, target: Option<Target>) {
        let mut servers = self.0.lock().unwrap();
        match target {
            Some(target) => servers.insert(server_id.to_owned(), target),
            None => servers.remove(server_id),
        };
    }
}

#[async_trait]
impl ServerDirectory for Directory {
    async fn target(&self, server_id: &str, leads_to: Option<&str>) -> Result<Option<Target>> {
        let servers = self.0.lock().unwrap();
        let beside = leads_to.and_then(|bridge| servers.get(&format!("{server_id}/{bridge}")));
        Ok(beside.or_else(|| servers.get(server_id)).cloned())
    }
}

/// The agents of the test's bridges: what each was told, and which of them cannot be reached.
#[derive(Default)]
pub struct Bridges {
    pub told: Mutex<HashMap<String, NameSet>>,
    pub closed: Mutex<Vec<IpAddr>>,
}

#[async_trait]
impl NameServers for Bridges {
    fn ready(&self) -> Vec<String> {
        vec!["frankfurt".into(), "moscow".into()]
    }
    async fn serve(&self, id: &str, set: NameSet) -> bool {
        self.told.lock().unwrap().insert(id.to_owned(), set.clone()) != Some(set)
    }
    async fn ranges(&self, codes: Vec<String>) -> Vec<CountryRanges> {
        codes.into_iter().map(|code| CountryRanges { code, ..Default::default() }).collect()
    }
    async fn answers(&self, ip: IpAddr, host: &str) -> bool {
        let told = self.told.lock().unwrap();
        let knows =
            |set: &NameSet| set.addresses.contains(&ip.to_string()) && set.names.iter().any(|name| name.host == host);
        !self.closed.lock().unwrap().contains(&ip) && told.values().any(knows)
    }
}

struct Mocked(String);

impl ProviderFactory for Mocked {
    fn open(&self, _: DnsProviderKind, token: &str) -> Box<dyn DnsProvider> {
        Box::new(Cloudflare::new(reqwest::Client::new(), &self.0, token))
    }
}

pub fn target(ip: &str) -> Target {
    Target {
        owner_id: "owner".into(),
        address: Some(PublicAddress { host: Some(ip.into()), port: 25565, bridged: false }),
        services: vec!["_minecraft._tcp".into()],
        ways: Vec::new(),
    }
}

pub struct Fixture {
    pub service: DomainService,
    pub directory: Arc<Directory>,
    pub memory: Arc<Memory>,
    pub bridges: Arc<Bridges>,
}

/// A service with one connected zone, `example.com`, and no directory yet.
pub fn unattached(api: &MockServer) -> (DomainService, Arc<Memory>) {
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
    let stores = Stores { zones: memory.clone(), domains: memory.clone() };
    (DomainService::new(stores, sealer, Arc::new(Mocked(api.uri()))), memory)
}

/// A service with one connected zone, `example.com`, and server `srv-1` at `ip`.
pub async fn service(api: &MockServer, ip: &str) -> Fixture {
    let (service, memory) = unattached(api);
    let directory = Arc::new(Directory::default());
    directory.set("srv-1", Some(target(ip)));
    let bridges = Arc::new(Bridges::default());
    service.attach(directory.clone(), bridges.clone());
    Fixture { service, directory, memory, bridges }
}

pub fn ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "success": true, "errors": [], "result": result }))
}

pub async fn listing(api: &MockServer, name: &str, records: Value) {
    Mock::given(method("GET"))
        .and(path(RECORDS))
        .and(query_param("name", name))
        .respond_with(ok(records))
        .mount(api)
        .await;
}

/// An A record of `smp.example.com`.
pub fn a_record(id: &str, ip: &str, comment: &str) -> Value {
    named_a(id, "smp.example.com", ip, comment)
}

pub fn named_a(id: &str, name: &str, ip: &str, comment: &str) -> Value {
    json!({ "id": id, "type": "A", "name": name, "content": ip, "ttl": 60, "proxied": false, "comment": comment })
}
