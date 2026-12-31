//! Renames, removed zones, replaced tokens and failures halfway through a change.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::json;
use voltrs::Result;
use wiremock::matchers::{bearer_token, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::applied;
use super::fakes::{
    Bridges, Fixture, Memory, RECORDS, Target, ZONE, first, listing, named_a, ok, service, target, unattached,
};
use crate::access::domain::Actor;
use crate::auth::domain::{Role, User};
use crate::domains::application::ServerDirectory;
use crate::domains::domain::{DomainStatus, RetiredName};
use crate::servers::domain::PublicAddress;

const OURS: &str = "managed by Demand srv-1";

fn failure(status: u16) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({
        "success": false, "errors": [{ "code": 1000, "message": "refused" }], "result": null
    }))
}

/// Removes the zone while the owner's save is on its way, as a concurrent remove would.
struct ZoneRemovedMeanwhile(Arc<Memory>);

#[async_trait]
impl ServerDirectory for ZoneRemovedMeanwhile {
    async fn target(&self, _: &str, _: Option<&str>) -> Result<Option<Target>> {
        self.0.zones.lock().unwrap().clear();
        Ok(Some(target("8.8.4.4")))
    }
}

#[tokio::test]
async fn a_zone_removed_during_a_save_is_refused_and_nothing_is_stored() {
    let api = MockServer::start().await;
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "x" }))).expect(0).mount(&api).await;
    let (service, memory) = unattached(&api);
    service.attach(Arc::new(ZoneRemovedMeanwhile(memory.clone())), Arc::new(Bridges::default()));

    let error = service.assign("srv-1", first("z1", "smp")).await.unwrap_err();
    assert!(format!("{error:?}").contains("zoneId"), "{error:?}");
    assert!(memory.domains.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_replaced_token_must_edit_the_same_zone() {
    let api = MockServer::start().await;
    let zones = |id: &str, name: &str| ok(json!([{ "id": id, "name": name }]));
    Mock::given(method("GET"))
        .and(path("/zones"))
        .and(bearer_token("good"))
        .respond_with(zones(ZONE, "example.com"))
        .mount(&api)
        .await;
    Mock::given(method("GET"))
        .and(path("/zones"))
        .and(bearer_token("other"))
        .respond_with(zones("ffff", "other.com"))
        .mount(&api)
        .await;
    let Fixture { service, memory, .. } = service(&api, "8.8.4.4").await;
    let sealed = || memory.zones.lock().unwrap()[0].sealed_token.clone();
    let before = sealed();
    let owner = User {
        id: "owner".into(),
        name: "Owner".into(),
        email: "owner@example.com".into(),
        email_verified: true,
        image: None,
        role: Role::Member,
        created_at: 0,
    };

    let error = service.replace_token(&Actor::new(owner.clone(), Vec::new()), "z1", "other").await.unwrap_err();
    assert!(format!("{error:?}").contains("cannot see example.com"), "{error:?}");
    assert_eq!(sealed(), before);
    service.replace_token(&Actor::new(owner.clone(), Vec::new()), "z1", "good").await.unwrap();
    assert_ne!(sealed(), before);
}

#[tokio::test]
async fn a_refused_first_name_is_kept_only_for_cleanup() {
    let api = MockServer::start().await;
    listing(&api, "new.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.new.example.com", json!([])).await;
    // The A record is created, the SRV record is refused, and the cleanup cannot delete the A record.
    Mock::given(method("POST"))
        .respond_with(ok(json!({ "id": "made" })))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&api)
        .await;
    Mock::given(method("POST")).respond_with(failure(400)).with_priority(2).mount(&api).await;
    let made = named_a("made", "new.example.com", "8.8.4.4", OURS);
    Mock::given(method("GET")).and(path(format!("{RECORDS}/made"))).respond_with(ok(made)).mount(&api).await;
    Mock::given(method("DELETE")).respond_with(failure(500)).up_to_n_times(1).with_priority(1).mount(&api).await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(1).with_priority(2).mount(&api).await;
    let Fixture { service, memory, .. } = service(&api, "8.8.4.4").await;

    service.assign("srv-1", first("z1", "new")).await.unwrap_err();
    // The server has no name, and the created id waits on the row for its delete.
    assert!(service.assignments("srv-1").await.unwrap().is_empty());
    let kept = memory.domains.lock().unwrap()[0].clone();
    assert!(kept.is_cleanup());
    let refused =
        RetiredName { zone_id: "z1".into(), name: "new".into(), record_ids: vec!["made".into()], leads_to: None };
    assert_eq!(kept.retired, [refused]);

    // The next pass deletes the record and the row, and never applies the refused name.
    service.reconcile_all(false).await.unwrap();
    assert!(memory.domains.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_rename_while_offline_keeps_the_old_records_until_the_new_ones_exist() {
    let api = MockServer::start().await;
    listing(&api, "new.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.new.example.com", json!([])).await;
    listing(&api, "old.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.old.example.com", json!([])).await;
    let old = named_a("olda", "old.example.com", "8.8.4.4", OURS);
    Mock::given(method("GET")).and(path(format!("{RECORDS}/olda"))).respond_with(ok(old)).mount(&api).await;
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "made" }))).mount(&api).await;
    let Fixture { service, directory, memory, .. } = service(&api, "8.8.4.4").await;
    memory.domains.lock().unwrap().push(applied("srv-1", "old", &["olda"], "8.8.4.4:25565"));
    let offline = PublicAddress { host: None, port: 25565, bridged: false };
    directory.set("srv-1", Some(Target { address: Some(offline), ..target("8.8.4.4") }));

    let (domain, _) = service.assign("srv-1", first("z1", "new")).await.unwrap();
    assert_eq!(domain.status, DomainStatus::Pending);
    let retired =
        RetiredName { zone_id: "z1".into(), name: "old".into(), record_ids: vec!["olda".into()], leads_to: None };
    assert_eq!(domain.retired, [retired]);
    assert!(api.received_requests().await.unwrap().iter().all(|request| request.method.as_str() == "GET"));

    Mock::given(method("DELETE"))
        .and(path(format!("{RECORDS}/olda")))
        .respond_with(ok(json!({})))
        .expect(1)
        .mount(&api)
        .await;
    directory.set("srv-1", Some(target("8.8.4.4")));
    service.reconcile_all(false).await.unwrap();
    let domain = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!((domain.status, domain.retired.len()), (DomainStatus::Applied, 0));
    assert_eq!(domain.record_ids, ["made", "made"]);
}

#[tokio::test]
async fn a_host_name_nobody_answers_for_leaves_the_records_as_they_are() {
    let api = MockServer::start().await;
    let Fixture { service, directory, memory, .. } = service(&api, "play.example.org").await;
    memory.domains.lock().unwrap().push(applied("srv-1", "old", &["olda"], "8.8.4.4:25565"));
    service.reconcile_all(true).await.unwrap();
    let kept = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!((kept.status, kept.applied_address.as_deref()), (DomainStatus::Applied, Some("8.8.4.4:25565")));

    memory.domains.lock().unwrap().clear();
    listing(&api, "new.example.com", json!([])).await;
    listing(&api, "_minecraft._tcp.new.example.com", json!([])).await;
    let (waiting, _) = service.assign("srv-1", first("z1", "new")).await.unwrap();
    assert_eq!(waiting.status, DomainStatus::Pending);
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "made" }))).expect(2).mount(&api).await;
    directory.set("srv-1", Some(target("8.8.4.4")));
    service.reconcile_all(false).await.unwrap();
    assert_eq!(service.assignments("srv-1").await.unwrap().remove(0).0.status, DomainStatus::Applied);
}

#[test]
fn a_bracketed_ipv6_address_is_read_as_an_ip() {
    let address = PublicAddress { host: Some("[2606:4700::1]".into()), port: 25565, bridged: true };
    assert_eq!(crate::domains::application::reconcile::endpoint(&address).as_deref(), Some("[2606:4700::1]:25565"));
}
