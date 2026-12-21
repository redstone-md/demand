//! Compute Engine against a local fake of its REST API: what is sent, how operations are followed, and how
//! refusals read.

mod support;

use demand_providers::gcp::GcpKey;
use demand_providers::{ComputeProvider, Market, ProviderError, VmState};
use serde_json::{Value, json};
use support::gcp::{EMAIL, Fake, PROJECT, handle, key_file, spec};
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn a_machine_is_created_with_labels_firewall_and_a_token_signed_by_the_key() {
    let fake = Fake::start().await;
    fake.no_firewall().await;
    fake.insert("europe-west1-b", json!({ "name": "op", "status": "RUNNING" })).await;
    fake.operation("zones/europe-west1-b", json!({ "name": "op", "status": "DONE" })).await;
    let cloud = fake.cloud("europe-west1");
    let created = cloud.create(&spec("e2-small", Market::OnDemand)).await.unwrap();
    assert_eq!((created.id.as_str(), created.zone.as_deref()), ("europe-west1-b/demand-0197", Some("europe-west1-b")));

    let claims = fake.verified_claims().await;
    assert_eq!(
        (claims["iss"].as_str(), claims["aud"].as_str()),
        (Some(EMAIL), Some("https://oauth2.googleapis.com/token"))
    );
    assert_eq!(fake.calls("/token").await.len(), 1, "one token serves every call");

    let rule = &fake.bodies("/global/firewalls").await[0];
    assert_eq!(rule["targetTags"], json!(["demand-game-servers"]));
    let vm = &fake.bodies("/zones/europe-west1-b/instances").await[0];
    assert_eq!(vm["labels"], json!({ "managed-by": "demand", "demand-machine": "0197" }));
    assert_eq!(vm["disks"][0]["initializeParams"]["labels"], vm["labels"]);
    assert_eq!(vm["disks"][0]["autoDelete"], true);
    assert_eq!(vm["tags"]["items"], rule["targetTags"]);
    assert_eq!(vm["scheduling"].get("provisioningModel"), None, "on demand unless asked");
    assert!(vm["metadata"]["items"][0]["value"].as_str().unwrap().contains("echo setup"));
}

#[tokio::test]
async fn a_full_zone_is_left_for_the_next_and_spot_machines_stop_when_taken_back() {
    let fake = Fake::start().await;
    fake.firewall("someone else's rule").await;
    let full = json!({ "code": "ZONE_RESOURCE_POOL_EXHAUSTED_WITH_DETAILS", "message": "try later" });
    fake.insert("us-central1-a", json!({ "name": "op", "status": "DONE", "error": { "errors": [full] } })).await;
    fake.insert("us-central1-b", json!({ "name": "op", "status": "DONE" })).await;
    let created = fake.cloud("us-central1").create(&spec("t2a-standard-1", Market::Spot)).await.unwrap();
    assert_eq!(created.zone.as_deref(), Some("us-central1-b"));
    let vm = &fake.bodies("/zones/us-central1-b/instances").await[0];
    assert_eq!(vm["scheduling"]["provisioningModel"], "SPOT");
    assert_eq!(vm["scheduling"]["instanceTerminationAction"], "STOP");
    assert!(vm["disks"][0]["initializeParams"]["sourceImage"].as_str().unwrap().ends_with("arm64"));
    assert!(fake.bodies("/global/firewalls").await.is_empty(), "an existing rule is kept as it is");
}

#[tokio::test]
async fn a_region_without_room_says_so() {
    let fake = Fake::start().await;
    fake.firewall("ours").await;
    let full = json!({ "errors": [{ "code": "ZONE_RESOURCE_POOL_EXHAUSTED", "message": "no room" }] });
    for zone in ["europe-west4-a", "europe-west4-b", "europe-west4-c"] {
        fake.insert(zone, json!({ "name": "op", "status": "DONE", "error": full })).await;
    }
    let refused = fake.cloud("europe-west4").create(&spec("e2-micro", Market::OnDemand)).await.unwrap_err();
    assert!(matches!(refused, ProviderError::Capacity(message) if message == "no room"));
}

#[tokio::test]
async fn a_quota_and_a_missing_role_are_told_apart_and_no_other_zone_is_tried() {
    for (reason, quota) in [("quotaExceeded", true), ("forbidden", false)] {
        let fake = Fake::start().await;
        fake.firewall("ours").await;
        let body = json!({ "error": { "code": 403, "message": "Why", "errors": [{ "reason": reason }] } });
        fake.answer("POST", "/zones/europe-west1-b/instances", ResponseTemplate::new(403).set_body_json(body)).await;
        let refused = fake.cloud("europe-west1").create(&spec("e2-micro", Market::OnDemand)).await.unwrap_err();
        assert!(matches!((&refused, quota), (ProviderError::Quota(_), true) | (ProviderError::Denied(_), false)));
        assert!(fake.calls("/zones/europe-west1-c/instances").await.is_empty());
    }
}

#[tokio::test]
async fn a_lost_answer_deletes_the_machine_it_may_have_made() {
    let fake = Fake::start().await;
    fake.firewall("ours").await;
    fake.answer("POST", "/zones/europe-west1-b/instances", ResponseTemplate::new(502)).await;
    fake.cloud("europe-west1").create(&spec("e2-micro", Market::OnDemand)).await.unwrap_err();
    assert_eq!(fake.calls("/zones/europe-west1-b/instances/demand-0197").await, ["DELETE"]);
}

#[tokio::test]
async fn states_are_mapped_and_a_deleted_machine_is_gone() {
    let fake = Fake::start().await;
    let cloud = fake.cloud("europe-west1");
    assert_eq!(cloud.status(&handle()).await.unwrap().state, VmState::Gone);
    cloud.delete(&handle()).await.unwrap();
    let running = json!({
        "status": "RUNNING",
        "networkInterfaces": [{ "accessConfigs": [{ "natIP": "203.0.113.7" }] }],
    });
    for (body, state, ip) in [
        (running, VmState::Running, Some("203.0.113.7")),
        (json!({ "status": "TERMINATED" }), VmState::Stopped, None),
        (json!({ "status": "STAGING" }), VmState::Pending, None),
        (json!({ "status": "PENDING_STOP" }), VmState::Stopping, None),
    ] {
        let once = ResponseTemplate::new(200).set_body_json(body);
        Mock::given(method("GET"))
            .and(path(format!("/compute/v1/projects/{PROJECT}/zones/europe-west1-b/instances/demand-0197")))
            .respond_with(once)
            .up_to_n_times(1)
            .with_priority(1)
            .mount(&fake.server)
            .await;
        let status = cloud.status(&handle()).await.unwrap();
        assert_eq!((status.state, status.public_ip.as_deref()), (state, ip));
    }
}

#[tokio::test]
async fn a_removed_account_takes_its_firewall_rule_with_it_but_not_while_machines_are_left() {
    for (left, deletes) in [(json!({}), 1), (json!({ "zones/x": { "instances": [{}] } }), 0)] {
        let fake = Fake::start().await;
        fake.firewall("Created by Demand: opens game ports on its machines").await;
        fake.answer("GET", "/aggregated/instances", ResponseTemplate::new(200).set_body_json(json!({ "items": left })))
            .await;
        let done = ResponseTemplate::new(200).set_body_json(json!({ "name": "op", "status": "DONE" }));
        fake.answer("DELETE", "/global/firewalls/demand-game-servers", done).await;
        fake.cloud("europe-west1").forget().await.unwrap();
        let calls = fake.calls("/global/firewalls/demand-game-servers").await;
        assert_eq!(calls.iter().filter(|method| *method == "DELETE").count(), deletes);
    }
}

#[tokio::test]
async fn a_revoked_key_is_denied_and_other_files_are_not_keys() {
    let fake = Fake::start().await;
    let refusal = json!({ "error": "invalid_grant", "error_description": "Invalid JWT Signature." });
    Mock::given(path("/token"))
        .respond_with(ResponseTemplate::new(400).set_body_json(refusal))
        .with_priority(1)
        .mount(&fake.server)
        .await;
    assert!(matches!(fake.cloud("europe-west1").verify().await, Err(ProviderError::Denied(_))));
    let mut hostile: Value = serde_json::from_str(key_file()).unwrap();
    hostile["project_id"] = json!("../../other");
    for json in ["{}", "not json", &hostile.to_string()] {
        assert!(matches!(GcpKey::parse(json), Err(ProviderError::Unsupported(_))));
    }
}
