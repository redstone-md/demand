//! Assigning names and reconciling, with the real Cloudflare client against a local mock of its API.

mod by_country;
mod fakes;
mod flows;
mod returns;

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::domains::application::{NameDraft, Which};
use crate::domains::domain::{DomainStatus, ServerDomain};
use fakes::{Fixture, RECORDS, a_record, first, listing, named_a, ok, service, target};

#[tokio::test]
async fn a_new_name_gets_an_a_and_an_srv_record() {
    let api = MockServer::start().await;
    listing(&api, "smp.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.smp.example.com", json!([])).await;
    Mock::given(method("POST")).and(path(RECORDS)).respond_with(ok(json!({ "id": "new" }))).expect(2).mount(&api).await;
    let Fixture { service, .. } = service(&api, "8.8.4.4").await;

    let (domain, _) = service.assign("srv-1", first("z1", "SMP")).await.unwrap();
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
    let Fixture { service, .. } = service(&api, "8.8.4.4").await;

    let error = service.assign("srv-1", first("z1", "smp")).await.unwrap_err();
    assert!(format!("{error:?}").contains("smp.example.com"), "{error:?}");
    assert!(service.assignments("srv-1").await.unwrap().is_empty());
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
    let Fixture { service, directory, .. } = service(&api, "8.8.4.4").await;
    let (domain, _) = service.assign("srv-1", first("z1", "smp")).await.unwrap();
    assert_eq!(domain.record_ids, vec!["reca", "recs"]);

    // An unchanged address costs no API call; a new one updates the A record only.
    service.reconcile_all(false).await.unwrap();
    directory.set("srv-1", Some(target("1.0.0.1")));
    service.reconcile_all(false).await.unwrap();
    let domain = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!(domain.applied_address.as_deref(), Some("1.0.0.1:25565"), "{:?}", domain.message);

    directory.set("srv-1", None);
    service.reconcile_all(false).await.unwrap();
    assert!(service.assignments("srv-1").await.unwrap().is_empty());
}

#[tokio::test]
async fn a_second_name_leads_to_another_bridge_until_that_is_gone() {
    let api = MockServer::start().await;
    for name in ["play", "ru"] {
        listing(&api, &format!("{name}.example.com"), json!([])).await;
        listing(&api, &format!("_minecraft._tcp.{name}.example.com"), json!([])).await;
    }
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "new" }))).mount(&api).await;
    Mock::given(method("GET"))
        .and(path(format!("{RECORDS}/new")))
        .respond_with(ResponseTemplate::new(404))
        .mount(&api)
        .await;
    let Fixture { service, directory, .. } = service(&api, "8.8.4.4").await;
    directory.set("srv-1/moscow", Some(target("1.0.0.1")));

    service.assign("srv-1", first("z1", "play")).await.unwrap();
    let ru = NameDraft { id: Which::New, leads_to: Some("moscow"), ..first("z1", "ru") };
    service.assign("srv-1", ru).await.unwrap();
    let addresses = async || {
        let names = service.assignments("srv-1").await.unwrap();
        names.into_iter().filter_map(|(domain, _)| domain.applied_address).collect::<Vec<_>>()
    };
    assert_eq!(addresses().await, ["8.8.4.4:25565", "1.0.0.1:25565"]);

    directory.set("srv-1/moscow", None);
    service.reconcile_all(false).await.unwrap();
    assert_eq!(addresses().await, ["8.8.4.4:25565", "8.8.4.4:25565"]);

    let ru = service.assignments("srv-1").await.unwrap().remove(1).0;
    service.unassign("srv-1", Some(&ru.id)).await.unwrap();
    assert_eq!(service.assignments("srv-1").await.unwrap().remove(0).0.name, "play");
}

fn applied(server_id: &str, name: &str, ids: &[&str], address: &str) -> ServerDomain {
    ServerDomain {
        id: server_id.into(),
        server_id: server_id.into(),
        leads_to: None,
        zone_id: "z1".into(),
        name: name.into(),
        record_ids: ids.iter().map(|id| (*id).to_owned()).collect(),
        applied_address: Some(address.into()),
        status: DomainStatus::Applied,
        message: None,
        retired: Vec::new(),
        updated_at: 0,
    }
}

#[tokio::test]
async fn one_failing_server_does_not_stop_the_pass() {
    let api = MockServer::start().await;
    // srv-1 was deleted and its record cannot be read; srv-2 moved and must still be updated.
    Mock::given(method("GET"))
        .and(path(format!("{RECORDS}/broken")))
        .respond_with(
            ResponseTemplate::new(500).set_body_json(json!({ "success": false, "errors": [], "result": null })),
        )
        .mount(&api)
        .await;
    let two = named_a("two", "two.example.com", "8.8.4.4", "managed by Demand srv-2");
    listing(&api, "two.example.com", json!([two.clone()])).await;
    Mock::given(method("GET")).and(path(format!("{RECORDS}/two"))).respond_with(ok(two)).mount(&api).await;
    Mock::given(method("PUT"))
        .and(path(format!("{RECORDS}/two")))
        .respond_with(ok(json!({})))
        .expect(1)
        .mount(&api)
        .await;
    let Fixture { service, directory, memory, .. } = service(&api, "8.8.4.4").await;
    directory.set("srv-1", None);
    directory.set("srv-2", Some(fakes::Target { services: Vec::new(), ..target("1.0.0.1") }));
    memory.domains.lock().unwrap().extend([
        applied("srv-1", "one", &["broken"], "8.8.4.4:25565"),
        applied("srv-2", "two", &["two"], "8.8.4.4:25565"),
    ]);

    service.reconcile_all(false).await.unwrap();
    let moved = service.assignments("srv-2").await.unwrap().remove(0).0;
    assert_eq!(moved.applied_address.as_deref(), Some("1.0.0.1:25565"));
    assert!(!service.assignments("srv-1").await.unwrap().is_empty(), "kept for the next pass");
}

#[tokio::test]
async fn a_new_name_that_fails_keeps_the_old_name_and_its_records() {
    let api = MockServer::start().await;
    listing(&api, "new.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.new.example.com", json!([])).await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({
            "success": false, "errors": [{ "code": 9005, "message": "Content for A record is invalid." }], "result": null
        })))
        .mount(&api)
        .await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(0).mount(&api).await;
    let Fixture { service, memory, .. } = service(&api, "8.8.4.4").await;
    memory.domains.lock().unwrap().push(applied("srv-1", "old", &["olda"], "8.8.4.4:25565"));

    let error = service.assign("srv-1", first("z1", "new")).await.unwrap_err();
    assert!(format!("{error:?}").contains("9005"), "{error:?}");
    let kept = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!((kept.name.as_str(), kept.record_ids.as_slice()), ("old", ["olda".to_owned()].as_slice()));
}
