//! A fake of Compute Engine and Google's token endpoint. Whatever a test does not set answers 404.

use std::sync::LazyLock;

use aws_lc_rs::encoding::{AsDer, Pkcs8V1Der};
use aws_lc_rs::rsa::{KeyPair, KeySize};
use aws_lc_rs::signature::KeyPair as _;
use base64::Engine;
use demand_providers::gcp::{Gcp, GcpKey};
use demand_providers::{Market, VmHandle, VmSpec};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub const PROJECT: &str = "my-games";
pub const EMAIL: &str = "demand@my-games.iam.gserviceaccount.com";

/// Made for this run, so no private key lives in the repository.
static KEY: LazyLock<(String, Vec<u8>)> = LazyLock::new(|| {
    let pair = KeyPair::generate(KeySize::Rsa2048).unwrap();
    let der: Pkcs8V1Der = pair.as_der().unwrap();
    let body = base64::engine::general_purpose::STANDARD.encode(der.as_ref());
    let lines: Vec<&str> = body.as_bytes().chunks(64).map(|line| std::str::from_utf8(line).unwrap()).collect();
    let label = "PRIVATE KEY";
    let pem = format!("-----BEGIN {label}-----\n{}\n-----END {label}-----\n", lines.join("\n"));
    let file = json!({
        "type": "service_account", "project_id": PROJECT, "private_key_id": "k1", "client_email": EMAIL,
        "private_key": pem, "token_uri": "https://attacker.example/token",
    });
    (file.to_string(), pair.public_key().as_ref().to_vec())
});

pub fn key_file() -> &'static str {
    &KEY.0
}

pub struct Fake {
    pub server: MockServer,
}

impl Fake {
    pub async fn start() -> Self {
        let server = MockServer::start().await;
        let issued = json!({ "access_token": "at-1", "expires_in": 3599, "token_type": "Bearer" });
        Mock::given(path("/token")).respond_with(ResponseTemplate::new(200).set_body_json(issued)).mount(&server).await;
        Self { server }
    }

    pub fn cloud(&self, region: &str) -> Gcp {
        Gcp::new(GcpKey::parse(key_file()).unwrap(), region.into(), Some(&self.server.uri())).unwrap()
    }

    pub async fn answer(&self, verb: &str, resource: &str, answer: ResponseTemplate) {
        let path = path(format!("/compute/v1/projects/{PROJECT}{resource}"));
        Mock::given(method(verb)).and(path).respond_with(answer).mount(&self.server).await;
    }

    pub async fn insert(&self, zone: &str, operation: Value) {
        let accepted = ResponseTemplate::new(200).set_body_json(operation);
        self.answer("POST", &format!("/zones/{zone}/instances"), accepted).await;
    }

    pub async fn operation(&self, scope: &str, operation: Value) {
        let answer = ResponseTemplate::new(200).set_body_json(operation);
        self.answer("GET", &format!("/{scope}/operations/op"), answer).await;
    }

    pub async fn firewall(&self, description: &str) {
        let rule = ResponseTemplate::new(200).set_body_json(json!({ "description": description }));
        self.answer("GET", "/global/firewalls/demand-game-servers", rule).await;
    }

    /// The project has no rule yet, and accepts a new one.
    pub async fn no_firewall(&self) {
        let done = ResponseTemplate::new(200).set_body_json(json!({ "name": "op", "status": "DONE" }));
        self.answer("POST", "/global/firewalls", done).await;
    }

    /// The methods called on a path, in order.
    pub async fn calls(&self, end: &str) -> Vec<String> {
        let requests = self.server.received_requests().await.unwrap();
        requests.iter().filter(|call| call.url.path().ends_with(end)).map(|call| call.method.to_string()).collect()
    }

    /// The JSON sent to a path, each with the token.
    pub async fn bodies(&self, end: &str) -> Vec<Value> {
        let requests = self.server.received_requests().await.unwrap();
        let sent = requests.iter().filter(|call| call.url.path().ends_with(end) && call.method.as_str() == "POST");
        sent.map(|call| {
            assert_eq!(call.headers["authorization"], "Bearer at-1");
            call.body_json().unwrap()
        })
        .collect()
    }

    /// The claims of the first assertion, once its signature is checked with the account's public key.
    pub async fn verified_claims(&self) -> Value {
        let requests = self.server.received_requests().await.unwrap();
        let form = &requests.iter().find(|call| call.url.path() == "/token").unwrap().body;
        let form = String::from_utf8(form.clone()).unwrap();
        let assertion = form.split("assertion=").nth(1).unwrap();
        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["https://oauth2.googleapis.com/token"]);
        decode::<Value>(assertion, &DecodingKey::from_rsa_der(&KEY.1), &validation).unwrap().claims
    }
}

pub fn spec(machine_type: &str, market: Market) -> VmSpec {
    VmSpec {
        name: "demand box".into(),
        machine_type: machine_type.into(),
        disk_gb: 16,
        market,
        user_data: "#!/bin/sh\necho setup\n".into(),
        machine_id: "0197".into(),
        image: None,
    }
}

pub fn handle() -> VmHandle {
    VmHandle { id: "europe-west1-b/demand-0197".into(), machine_id: "0197".into(), market: Market::OnDemand }
}
