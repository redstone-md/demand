//! The Cloudflare client against a local mock of API v4: the requests it sends and how it reads answers.

use serde_json::{Value, json};
use wiremock::matchers::{bearer_token, body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::Cloudflare;
use crate::domains::domain::{DesiredRecord, DnsError, DnsProvider, RecordData, TTL, marker};

const ZONE: &str = "023e105f4ecef8ad9ca31a8372d0c353";

fn ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "success": true, "errors": [], "messages": [], "result": result }))
}

fn client(server: &MockServer) -> Cloudflare {
    Cloudflare::new(reqwest::Client::new(), &server.uri(), "token-1")
}

fn address(ip: &str) -> DesiredRecord {
    DesiredRecord { name: "smp.example.com".into(), data: RecordData::Address(ip.parse().unwrap()) }
}

#[tokio::test]
async fn creates_an_unproxied_record_with_the_marker_and_a_short_ttl() {
    let server = MockServer::start().await;
    let expected = json!({
        "type": "A", "name": "smp.example.com", "content": "198.51.100.4",
        "proxied": false, "ttl": TTL, "comment": marker("srv-1"),
    });
    Mock::given(method("POST"))
        .and(path(format!("/zones/{ZONE}/dns_records")))
        .and(bearer_token("token-1"))
        .and(body_json(expected))
        .respond_with(ok(json!({ "id": "rec1" })))
        .expect(1)
        .mount(&server)
        .await;
    let id = client(&server).create(ZONE, &address("198.51.100.4"), &marker("srv-1")).await.unwrap();
    assert_eq!(id, "rec1");
}

#[tokio::test]
async fn an_srv_record_is_sent_as_data_and_read_back() {
    let server = MockServer::start().await;
    let srv = DesiredRecord {
        name: "_minecraft._tcp.smp.example.com".into(),
        data: RecordData::Srv { priority: 0, weight: 5, port: 25566, target: "smp.example.com".into() },
    };
    let body = json!({
        "type": "SRV", "name": "_minecraft._tcp.smp.example.com",
        "data": { "priority": 0, "weight": 5, "port": 25566, "target": "smp.example.com" },
        "ttl": TTL, "comment": "managed by Demand srv-1",
    });
    Mock::given(method("PUT"))
        .and(path(format!("/zones/{ZONE}/dns_records/rec2")))
        .and(body_json(body))
        .respond_with(ok(json!({ "id": "rec2" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/zones/{ZONE}/dns_records")))
        .and(query_param("name", "_minecraft._tcp.smp.example.com"))
        .respond_with(ok(json!([{
            "id": "rec2", "type": "SRV", "name": "_minecraft._tcp.smp.example.com",
            "content": "5 25566 smp.example.com", "priority": 0, "ttl": 60, "proxied": false,
            "comment": "managed by Demand srv-1"
        }])))
        .mount(&server)
        .await;
    let cloudflare = client(&server);
    cloudflare.update(ZONE, "rec2", &srv, &marker("srv-1")).await.unwrap();
    let records = cloudflare.records(ZONE, &srv.name).await.unwrap();
    assert_eq!(records[0].data.as_ref(), Some(&srv.data));
    assert_eq!(records[0].ttl, TTL);
}

#[tokio::test]
async fn deleting_a_record_that_is_gone_succeeds() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path(format!("/zones/{ZONE}/dns_records/rec3")))
        .respond_with(ok(json!({ "id": "rec3" })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path(format!("/zones/{ZONE}/dns_records/gone")))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "success": false, "errors": [{ "code": 81044, "message": "Record does not exist." }], "result": null
        })))
        .mount(&server)
        .await;
    let cloudflare = client(&server);
    cloudflare.delete(ZONE, "rec3").await.unwrap();
    cloudflare.delete(ZONE, "gone").await.unwrap();
}

#[tokio::test]
async fn a_token_without_permission_is_reported_as_denied() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/zones"))
        .respond_with(ResponseTemplate::new(403).set_body_json(json!({
            "success": false, "errors": [{ "code": 9109, "message": "Unauthorized to access requested resource" }],
            "result": null
        })))
        .mount(&server)
        .await;
    let error = client(&server).zones().await.unwrap_err();
    assert!(matches!(error, DnsError::Denied(message) if message.contains("9109")));
}

#[tokio::test]
async fn records_on_later_pages_are_read() {
    let server = MockServer::start().await;
    let record = |id: &str, ip: &str| json!({ "id": id, "type": "A", "name": "smp.example.com", "content": ip, "ttl": 60, "proxied": false });
    let page = |page: u32, records: Value| {
        ResponseTemplate::new(200).set_body_json(json!({
            "success": true, "errors": [], "result": records,
            "result_info": { "page": page, "total_pages": 2 }
        }))
    };
    for (number, answer) in
        [("1", page(1, json!([record("one", "1.1.1.1")]))), ("2", page(2, json!([record("two", "1.0.0.1")])))]
    {
        Mock::given(method("GET"))
            .and(path(format!("/zones/{ZONE}/dns_records")))
            .and(query_param("name", "smp.example.com"))
            .and(query_param("page", number))
            .respond_with(answer)
            .expect(1)
            .mount(&server)
            .await;
    }
    let records = client(&server).records(ZONE, "smp.example.com").await.unwrap();
    let ids: Vec<&str> = records.iter().map(|record| record.id.as_str()).collect();
    assert_eq!(ids, ["one", "two"]);
}
