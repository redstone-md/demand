//! The whole exchange on a real database, as an app and the person go through it.

use super::{Asked, ConnectionService, ExchangeCode, Refusal, Registration, TokenPair};
use crate::connections::domain::Scope;
use crate::connections::infrastructure::repository;
use crate::db::Database;

const SITE: &str = "https://demand.example";
const CALLBACK: &str = "https://chatgpt.com/connector/oauth/abc";
/// The example pair of RFC 7636, appendix B.
const VERIFIER: &str = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
const CHALLENGE: &str = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";

async fn service() -> ConnectionService {
    let path = std::env::temp_dir().join(format!("demand-connections-{}.db", uuid::Uuid::new_v4().simple()));
    let db = Database::connect(&format!("sqlite://{}?mode=rwc", path.display())).await.unwrap();
    db.prepare().await.unwrap();
    ConnectionService::new(repository(&db), SITE.into())
}

async fn asked(service: &ConnectionService) -> Asked {
    let registration = Registration { name: Some("Chat\u{202e}GPT\n".into()), redirect_uris: vec![CALLBACK.into()] };
    let client = service.register(registration).await.unwrap();
    assert_eq!(client.name, "ChatGPT");
    Asked {
        client_id: client.id,
        redirect_uri: CALLBACK.into(),
        response_type: "code".into(),
        code_challenge: CHALLENGE.into(),
        code_challenge_method: "S256".into(),
        state: Some("a b".into()),
        scope: Some("view manage".into()),
        resource: Some(format!("{SITE}/mcp")),
    }
}

async fn code(service: &ConnectionService, asked: &Asked, scope: Scope) -> String {
    let location = url::Url::parse(&service.approve("ada", asked, scope).await.unwrap()).unwrap();
    let query: std::collections::HashMap<_, _> = location.query_pairs().into_owned().collect();
    assert_eq!((query["state"].as_str(), query["iss"].as_str()), ("a b", SITE));
    query["code"].clone()
}

async fn spend(service: &ConnectionService, asked: &Asked, code: &str, verifier: &str) -> Result<TokenPair, Refusal> {
    let input = ExchangeCode { code, client_id: &asked.client_id, redirect_uri: CALLBACK, verifier, resource: None };
    service.exchange(input).await
}

async fn works(service: &ConnectionService, pair: &TokenPair) -> Option<(String, Scope)> {
    service.resolve(&format!("Bearer {}", pair.access)).await.unwrap()
}

#[tokio::test]
async fn an_approved_app_gets_tokens_that_renew_until_it_is_disconnected() {
    let service = service().await;
    let asked = asked(&service).await;
    let code = code(&service, &asked, Scope::View).await;
    assert!(service.list("ada").await.unwrap().is_empty(), "an unspent approval is not a connection yet");
    let first = spend(&service, &asked, &code, VERIFIER).await.unwrap();
    assert_eq!(works(&service, &first).await, Some(("ada".into(), Scope::View)));

    let second = service.refresh(&first.refresh, &asked.client_id, None).await.unwrap();
    assert!(works(&service, &first).await.is_none());
    assert!(works(&service, &second).await.is_some());

    let apps = service.list("ada").await.unwrap();
    assert_eq!((apps[0].name.as_str(), apps[0].host.as_str()), ("ChatGPT", "chatgpt.com"));
    service.disconnect("bob", &apps[0].id).await.unwrap();
    assert!(works(&service, &second).await.is_some(), "only the owner disconnects an app");
    service.disconnect("ada", &apps[0].id).await.unwrap();
    assert!(works(&service, &second).await.is_none());
    assert!(service.refresh(&second.refresh, &asked.client_id, None).await.is_err());
}

#[tokio::test]
async fn a_code_that_comes_twice_or_without_its_proof_ends_the_connection() {
    let service = service().await;
    let asked = asked(&service).await;
    let once = code(&service, &asked, Scope::Manage).await;
    let pair = spend(&service, &asked, &once, VERIFIER).await.unwrap();
    assert!(spend(&service, &asked, &once, VERIFIER).await.is_err());
    assert!(works(&service, &pair).await.is_none());

    let stolen = code(&service, &asked, Scope::Manage).await;
    assert!(spend(&service, &asked, &stolen, &"x".repeat(43)).await.is_err());
    assert!(spend(&service, &asked, &stolen, VERIFIER).await.is_err());
}

#[tokio::test]
async fn a_replaced_refresh_token_works_once_more_but_an_older_one_ends_the_connection() {
    let service = service().await;
    let asked = asked(&service).await;
    let code = code(&service, &asked, Scope::View).await;
    let first = spend(&service, &asked, &code, VERIFIER).await.unwrap();
    service.refresh(&first.refresh, &asked.client_id, None).await.unwrap();
    // The answer above got lost on its way, so the app sends the same token again.
    let last = service.refresh(&first.refresh, &asked.client_id, None).await.unwrap();
    assert!(works(&service, &last).await.is_some());

    assert!(service.refresh(&first.refresh, &asked.client_id, None).await.is_err());
    assert!(works(&service, &last).await.is_none());
}

#[tokio::test]
async fn requests_with_another_address_target_or_wider_access_are_refused() {
    let service = service().await;
    let good = asked(&service).await;
    let refused = async |asked: Asked, scope| service.approve("ada", &asked, scope).await.is_err();
    assert!(refused(Asked { redirect_uri: "https://evil.com/".into(), ..good.clone() }, Scope::View).await);
    assert!(refused(Asked { resource: Some("https://other.example/mcp".into()), ..good.clone() }, Scope::View).await);
    assert!(refused(Asked { code_challenge_method: "plain".into(), ..good.clone() }, Scope::View).await);
    assert!(refused(Asked { scope: Some("view".into()), ..good.clone() }, Scope::Manage).await);
    assert!(!refused(good, Scope::Manage).await);
}
