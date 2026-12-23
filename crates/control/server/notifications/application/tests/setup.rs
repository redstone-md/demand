//! Connecting a Telegram bot, and what becomes of its token.

use sea_orm::{ConnectionTrait, Statement};
use serde_json::{Value, json};
use wiremock::{MockServer, ResponseTemplate};

use super::{Bench, OWNER, TOKEN, WEBHOOK_PATH};
use crate::notifications::application::{Notifier, Search};
use crate::notifications::domain::{Channel, Event, Refusal, What};

fn method(name: &str) -> String {
    format!("/bot{TOKEN}/{name}")
}

fn ok(result: Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "ok": true, "result": result }))
}

/// A bot that was added, and what it heard since.
async fn bot(bench: &Bench, heard: impl Fn(&Channel) -> Value) -> Channel {
    bench.on("POST", &method("getMe"), ok(json!({ "username": "my_demand_bot", "first_name": "Demand" }))).await;
    bench.on("POST", &method("sendMessage"), ok(json!({ "message_id": 1 }))).await;
    let channel = bench.service.add_telegram(OWNER, TOKEN, Default::default()).await.unwrap();
    bench.on("POST", &method("getUpdates"), ok(heard(&channel))).await;
    channel
}

fn start(chat: i64, name: &str, text: &str) -> Value {
    json!({ "update_id": chat, "message": { "chat": { "id": chat, "type": "private", "first_name": name }, "text": text } })
}

#[tokio::test]
async fn start_from_the_setup_link_connects_the_chat_and_messages_go_there() {
    let bench = Bench::new().await;
    let heard = |channel: &Channel| {
        json!([start(5, "Stranger", "/start"), start(42, "Andy", &format!("/start {}", channel.start_code()))])
    };
    let channel = bot(&bench, heard).await;
    assert!(matches!(bench.service.find_chat(OWNER, &channel.id).await.unwrap(), Search::Connected));
    assert_eq!(bench.service.own(OWNER, &channel.id).await.unwrap().place, "Andy");
    bench.service.tell(Event::server("s1", What::BackupFailed { reason: "disk <full>".into() }));
    let sent = bench.sent(&method("sendMessage"), 1).await;
    assert_eq!((sent[0]["chat_id"].as_str(), sent[0]["parse_mode"].as_str()), (Some("42"), Some("HTML")));
    let text = sent[0]["text"].as_str().unwrap();
    assert!(text.starts_with("The backup of <code>&lt;b&gt;S&amp;P&lt;/b&gt; @everyone **1**</code> failed"), "{text}");
    assert!(text.contains("<code>disk &lt;full&gt;</code>") && text.ends_with("/servers/s1/backups"), "{text}");
}

#[tokio::test]
async fn a_chat_without_the_code_is_only_offered() {
    let bench = Bench::new().await;
    let channel = bot(&bench, |_| json!([start(5, "Stranger", "/start")])).await;
    let Search::Offered(chats) = bench.service.find_chat(OWNER, &channel.id).await.unwrap() else {
        panic!("a stranger's chat was taken")
    };
    assert_eq!(chats.len(), 1);
    assert!(bench.service.choose_chat("someone-else", &channel.id, "5").await.is_err());
    bench.service.choose_chat(OWNER, &channel.id, "5").await.unwrap();
    assert_eq!(bench.service.own(OWNER, &channel.id).await.unwrap().chat, "5");
}

#[tokio::test]
async fn a_blocked_bot_is_marked_with_the_reason() {
    let bench = Bench::new().await;
    let channel = bot(&bench, |channel| json!([start(42, "Andy", &format!("/start {}", channel.start_code()))])).await;
    bench.service.find_chat(OWNER, &channel.id).await.unwrap();
    bench.api.reset().await;
    let blocked = json!({ "ok": false, "error_code": 403, "description": "Forbidden: bot was blocked by the user" });
    bench.on("POST", &method("sendMessage"), ResponseTemplate::new(403).set_body_json(blocked)).await;
    bench.service.tell(Event::server("s1", What::Crashed { restart: None }));
    assert_eq!(bench.sent(&method("sendMessage"), 1).await.len(), 1);
    assert_eq!(bench.service.own(OWNER, &channel.id).await.unwrap().refused, Some(Refusal::BotBlocked));
}

#[tokio::test]
async fn secrets_are_sealed_and_never_part_of_an_error() {
    let bench = Bench::new().await;
    bot(&bench, |_| json!([])).await;
    let rows =
        Statement::from_string(bench.db.get_database_backend(), "SELECT sealed_secret FROM notification_channels");
    let stored: String = bench.db.query_one_raw(rows).await.unwrap().unwrap().try_get("", "sealed_secret").unwrap();
    assert!(!stored.contains("secret_token") && !stored.is_empty());

    // Nobody listens there, so the HTTP client fails with an error that names the whole URL.
    let offline = Bench::at(MockServer::start().await, "http://127.0.0.1:1").await;
    let telegram = offline.service.add_telegram(OWNER, TOKEN, Default::default()).await.err().unwrap();
    assert_eq!(telegram.message(), "Telegram does not answer. Try again in a minute.");
    let url = format!("https://discord.com{WEBHOOK_PATH}");
    let discord = offline.service.add_discord(OWNER, &url, Default::default()).await.err().unwrap();
    assert_eq!(discord.message(), "Discord does not answer. Try again in a minute.");
}
