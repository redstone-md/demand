//! Names that lead by country: handed over to the bridges once those answer, and taken back.

use std::net::IpAddr;

use serde_json::{Value, json};
use wiremock::matchers::{body_partial_json, method, path};
use wiremock::{Mock, MockServer};

use super::fakes::{Fixture, RECORDS, a_record, first, listing, ok, service, target};
use crate::domains::application::{NameDraft, Target, Way};
use crate::domains::domain::{BY_COUNTRY, DomainStatus};

const FRANKFURT: &str = "8.8.4.4";
const MOSCOW: &str = "1.0.0.1";

fn both() -> Target {
    let way = |machine: &str, ip: &str, countries: &[&str]| Way {
        machine_id: machine.into(),
        machine: machine.into(),
        ip: Some(ip.parse().unwrap()),
        port: 25565,
        countries: countries.iter().map(|code| (*code).to_owned()).collect(),
        outdated: false,
    };
    Target { ways: vec![way("frankfurt", FRANKFURT, &[]), way("moscow", MOSCOW, &["RU"])], ..target(FRANKFURT) }
}

/// The zone's names are free, but for `play` at the server's plain address.
async fn api() -> MockServer {
    let api = MockServer::start().await;
    let mut ours = a_record("plain", FRANKFURT, "managed by Demand srv-1");
    ours["name"] = json!("play.example.com");
    listing(&api, "play.example.com", json!([ours])).await;
    for name in ["_minecraft._tcp.play", "ns1-play", "ns2-play"] {
        listing(&api, &format!("{name}.example.com"), json!([])).await;
    }
    Mock::given(method("GET")).and(path(format!("{RECORDS}/plain"))).respond_with(ok(ours)).mount(&api).await;
    api
}

/// Expects a record with `content` to be made `times`.
async fn makes(api: &MockServer, kind: &str, name: &str, content: &str, times: u64) {
    let record = json!({ "type": kind, "name": format!("{name}.example.com"), "content": content });
    let made: Value = json!({ "id": format!("{name}-{content}") });
    Mock::given(method("POST")).and(body_partial_json(record)).respond_with(ok(made)).expect(times).mount(api).await;
}

#[tokio::test]
async fn a_name_is_handed_over_to_the_bridges_that_answer() {
    let api = api().await;
    makes(&api, "A", "ns1-play", FRANKFURT, 1).await;
    makes(&api, "NS", "play", "ns1-play.example.com", 1).await;
    makes(&api, "A", "ns2-play", MOSCOW, 0).await;
    Mock::given(method("DELETE"))
        .and(path(format!("{RECORDS}/plain")))
        .respond_with(ok(json!({})))
        .expect(1)
        .mount(&api)
        .await;
    let Fixture { service, directory, bridges, .. } = service(&api, FRANKFURT).await;
    directory.set("srv-1/country", Some(both()));
    let moscow: IpAddr = MOSCOW.parse().unwrap();
    bridges.closed.lock().unwrap().push(moscow);

    let draft = NameDraft { leads_to: Some(BY_COUNTRY), ..first("z1", "play") };
    let (domain, _) = service.assign("srv-1", draft).await.unwrap();
    assert_eq!(domain.status, DomainStatus::Pending, "the bridges have not heard of it yet");

    service.reconcile_all(false).await.unwrap();
    let domain = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!(domain.status, DomainStatus::Pending, "nor are they asked before they have");

    assert!(service.publish().await.unwrap());
    assert!(!service.publish().await.unwrap(), "nothing new the second time");
    let told = bridges.told.lock().unwrap()["moscow"].clone();
    let name = &told.names[0];
    assert_eq!((name.host.as_str(), told.addresses.as_slice()), ("play.example.com", [MOSCOW.to_owned()].as_slice()));
    let answers: Vec<_> = name.answers.iter().map(|answer| (answer.address.as_str(), answer.countries.len())).collect();
    assert_eq!(answers, [(FRANKFURT, 0), (MOSCOW, 1)]);
    assert_eq!(told.countries[0].code, "RU");

    service.reconcile_all(false).await.unwrap();
    let domain = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!(domain.status, DomainStatus::Applied, "{:?}", domain.message);
    assert!(domain.message.unwrap().ends_with("firewall of: moscow."));
}

#[tokio::test]
async fn a_name_nobody_answers_for_keeps_its_records() {
    let api = api().await;
    Mock::given(method("POST")).respond_with(ok(json!({ "id": "x" }))).expect(0).mount(&api).await;
    Mock::given(method("DELETE")).respond_with(ok(json!({}))).expect(0).mount(&api).await;
    let Fixture { service, directory, bridges, .. } = service(&api, FRANKFURT).await;
    directory.set("srv-1/country", Some(both()));
    bridges.closed.lock().unwrap().extend([FRANKFURT, MOSCOW].map(|ip| ip.parse::<IpAddr>().unwrap()));

    let draft = NameDraft { leads_to: Some(BY_COUNTRY), ..first("z1", "play") };
    service.assign("srv-1", draft).await.unwrap();
    service.publish().await.unwrap();
    service.reconcile_all(false).await.unwrap();
    let domain = service.assignments("srv-1").await.unwrap().remove(0).0;
    assert_eq!(domain.status, DomainStatus::Error);
    assert!(domain.message.unwrap().ends_with("firewall of: frankfurt, moscow."));
}
