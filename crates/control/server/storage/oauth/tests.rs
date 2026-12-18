//! The drive OAuth flow against a local token endpoint, so no real account is needed.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::{DriveApp, DriveApps, Return};
use crate::config::OAuthCredentials;
use crate::storage::domain::StorageKind;

/// Answers one request per item of `answers` with that JSON, and returns the request bodies it got.
pub(crate) async fn token_endpoint(answers: Vec<&'static str>) -> (String, tokio::task::JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("a free port");
    let url = format!("http://{}/token", listener.local_addr().expect("bound"));
    let server = tokio::spawn(async move {
        let mut bodies = Vec::new();
        for answer in answers {
            let (mut socket, _) = listener.accept().await.expect("a request");
            bodies.push(read_body(&mut socket).await);
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{answer}",
                answer.len()
            );
            socket.write_all(response.as_bytes()).await.expect("writable");
        }
        bodies
    });
    (url, server)
}

/// Reads one request: the headers, then exactly `content-length` bytes of body. A single read may stop
/// anywhere, and waiting for EOF would hang, since the client waits for the answer.
async fn read_body(socket: &mut tokio::net::TcpStream) -> String {
    let mut request = Vec::new();
    let mut chunk = [0; 4096];
    let body_start = loop {
        if let Some(end) = request.windows(4).position(|window| window == b"\r\n\r\n") {
            break end + 4;
        }
        let read = socket.read(&mut chunk).await.expect("readable");
        assert!(read > 0, "the request ended before its headers");
        request.extend_from_slice(&chunk[..read]);
    };
    let headers = String::from_utf8_lossy(&request[..body_start]).to_ascii_lowercase();
    let length = headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length:"))
        .map_or(0, |value| value.trim().parse::<usize>().expect("a numeric content-length"));
    while request.len() < body_start + length {
        let read = socket.read(&mut chunk).await.expect("readable");
        assert!(read > 0, "the request ended before its body");
        request.extend_from_slice(&chunk[..read]);
    }
    String::from_utf8_lossy(&request[body_start..body_start + length]).into_owned()
}

fn apps(token_url: String) -> DriveApps {
    let credentials = OAuthCredentials { client_id: "app".into(), client_secret: "shh".into() };
    let app = DriveApp { token_url, ..DriveApp::new(StorageKind::Dropbox, credentials) };
    DriveApps::new(vec![app], "https://panel.example/")
}

#[tokio::test]
async fn a_connection_trades_the_code_with_pkce_and_refreshes_later() {
    let (url, server) = token_endpoint(vec![
        r#"{"access_token":"first","token_type":"bearer","expires_in":14400,"refresh_token":"lasting","uid":"1"}"#,
        r#"{"access_token":"second","token_type":"bearer","expires_in":14400}"#,
    ])
    .await;
    let apps = apps(url);

    let authorization = apps.authorize(StorageKind::Dropbox).expect("an app is set");
    let consent = url::Url::parse(&authorization.url).expect("a URL");
    let query: std::collections::HashMap<_, _> = consent.query_pairs().into_owned().collect();
    assert_eq!(query["state"], authorization.state);
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(query["token_access_type"], "offline");
    assert_eq!(query["redirect_uri"], "https://panel.example/storage/oauth/dropbox/callback");

    let tokens = apps.exchange(StorageKind::Dropbox, "code".into(), authorization.verifier.clone()).await.unwrap();
    assert_eq!((tokens.access_token.as_str(), tokens.refresh_token.as_deref()), ("first", Some("lasting")));
    let refreshed = apps.refresh(StorageKind::Dropbox, "lasting").await.unwrap();
    assert_eq!((refreshed.access_token.as_str(), refreshed.refresh_token), ("second", None));

    let bodies = server.await.unwrap();
    assert!(bodies[0].contains(&format!("code_verifier={}", authorization.verifier)));
    assert!(bodies[0].contains("client_secret=shh"));
    assert!(bodies[1].contains("grant_type=refresh_token") && bodies[1].contains("refresh_token=lasting"));
}

#[tokio::test]
async fn a_drive_without_a_refresh_token_is_not_connected() {
    let (url, _server) = token_endpoint(vec![r#"{"access_token":"brief","token_type":"bearer"}"#]).await;
    let error = apps(url).exchange(StorageKind::Dropbox, "code".into(), "verifier".into()).await.unwrap_err();
    assert!(error.message().contains("no lasting access"));
}

#[test]
fn google_drive_falls_back_to_the_built_in_client_and_its_loopback_redirect() {
    let builtin = DriveApp::choose(StorageKind::Gdrive, None).expect("a built-in client");
    assert_eq!(builtin.returns, Return::Paste);
    assert_eq!(builtin.credentials.client_id, demand_oauth_clients::GDRIVE.client_id);
    let apps = DriveApps::new(vec![builtin], "https://panel.example");
    assert_eq!(apps.redirect_uri(StorageKind::Gdrive), "http://127.0.0.1:47913/storage/oauth/gdrive/callback");

    let own = OAuthCredentials { client_id: "web".into(), client_secret: "shh".into() };
    let configured = DriveApp::choose(StorageKind::Gdrive, Some(own)).unwrap();
    assert_eq!((configured.returns, configured.credentials.client_id.as_str()), (Return::Callback, "web"));
    let apps = DriveApps::new(vec![configured], "https://panel.example");
    assert_eq!(apps.redirect_uri(StorageKind::Gdrive), "https://panel.example/storage/oauth/gdrive/callback");

    // Other drives have no built-in client.
    assert!(DriveApp::choose(StorageKind::Dropbox, None).is_none());
}
