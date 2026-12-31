//! Taking back a name the server is leaving, and removing the zone of a name it is moving to.

use serde_json::json;
use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::applied;
use super::fakes::{Fixture, RECORDS, ZONE, first, listing, named_a, ok, service};
use crate::access::domain::Actor;
use crate::auth::domain::{Role, User};
use crate::domains::domain::{DnsProviderKind, DnsZone, DomainStatus, RetiredName, ServerDomain};

const OURS: &str = "managed by Demand srv-1";

fn leaving(zone_id: &str, name: &str, ids: &[&str]) -> RetiredName {
    RetiredName {
        zone_id: zone_id.into(),
        name: name.into(),
        record_ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        leads_to: None,
    }
}

/// Moving from `old` in z1 to `new` in `zone_id`, while the machine was offline.
fn moving(zone_id: &str) -> ServerDomain {
    ServerDomain {
        zone_id: zone_id.into(),
        applied_address: None,
        status: DomainStatus::Pending,
        retired: vec![leaving("z1", "old", &["olda"])],
        ..applied("srv-1", "new", &[], "")
    }
}

#[tokio::test]
async fn taking_back_a_name_keeps_its_records_and_ids() {
    let api = MockServer::start().await;
    listing(&api, "old.example.com", json!([named_a("olda", "old.example.com", "8.8.4.4", OURS)])).await;
    listing(&api, "_minecraft._tcp.old.example.com", json!([])).await;
    listing(&api, "new.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.new.example.com", json!([])).await;
    let refused = json!({ "success": false, "errors": [{ "code": 1000, "message": "refused" }], "result": null });
    Mock::given(method("POST")).respond_with(ResponseTemplate::new(400).set_body_json(refused)).mount(&api).await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(0).mount(&api).await;
    let Fixture { service, memory, .. } = service(&api, "8.8.4.4").await;
    memory.domains.lock().unwrap().push(moving("z1"));

    // The SRV record is refused: the name the server is leaving keeps its A record and stays retired.
    service.assign("srv-1", first("z1", "old")).await.unwrap_err();
    assert_eq!(memory.domains.lock().unwrap()[0], moving("z1"));

    Mock::given(method("POST")).respond_with(ok(json!({ "id": "made" }))).with_priority(1).mount(&api).await;
    let (domain, _) = service.assign("srv-1", first("z1", "old")).await.unwrap();
    assert_eq!(
        (domain.status, domain.record_ids.as_slice()),
        (DomainStatus::Applied, ["olda".to_owned(), "made".to_owned()].as_slice())
    );
    assert!(domain.retired.is_empty());
}

#[tokio::test]
async fn removing_the_zone_of_a_pending_rename_gives_the_old_name_back() {
    let api = MockServer::start().await;
    listing(&api, "new.example.net", json!([])).await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(0).mount(&api).await;
    let Fixture { service, memory, .. } = service(&api, "8.8.4.4").await;
    let other = DnsZone { id: "z2".into(), name: "example.net".into(), ..memory.zones.lock().unwrap()[0].clone() };
    assert_eq!((other.provider, other.zone_id.as_str()), (DnsProviderKind::Cloudflare, ZONE));
    memory.zones.lock().unwrap().push(other);
    memory.domains.lock().unwrap().push(moving("z2"));
    let owner = User {
        id: "owner".into(),
        name: "Owner".into(),
        email: "owner@example.com".into(),
        email_verified: true,
        image: None,
        role: Role::Member,
        created_at: 0,
    };

    service.remove_zone(&Actor::new(owner.clone(), Vec::new()), "z2", true).await.unwrap();
    let back = memory.domains.lock().unwrap()[0].clone();
    assert_eq!((back.zone_id.as_str(), back.name.as_str(), back.status), ("z1", "old", DomainStatus::Pending));
    assert_eq!((back.record_ids.as_slice(), back.retired.len()), (["olda".to_owned()].as_slice(), 0));
    assert!(
        api.received_requests()
            .await
            .unwrap()
            .iter()
            .all(|request| !request.url.path().starts_with(&format!("{RECORDS}/olda")))
    );
}
