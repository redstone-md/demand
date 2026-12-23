//! What reaches a channel, how often, and what happens when a service refuses it.

use std::time::{Duration, Instant};

use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

use super::{Bench, OWNER, WEBHOOK_PATH};
use crate::notifications::application::Notifier;
use crate::notifications::domain::{Event, Refusal, What};

#[tokio::test]
async fn a_crash_loop_is_one_message_and_one_when_it_is_given_up() {
    let bench = Bench::new().await;
    bench.discord().await;
    for attempt in 1..=3 {
        bench.service.tell(Event::server("s1", What::Crashed { restart: Some((attempt, 3)) }));
        bench.sent(WEBHOOK_PATH, 1).await;
    }
    bench.service.tell(Event::server("s1", What::GaveUp { attempts: 3 }));
    let sent = bench.sent(WEBHOOK_PATH, 2).await;
    assert_eq!(sent.len(), 2, "{sent:?}");
    let text = sent[0]["content"].as_str().unwrap();
    // The name keeps its characters and none of their meaning.
    assert_eq!(
        text,
        "**\\<b\\>S\\&P\\<\\/b\\> \\@everyone \\*\\*1\\*\\*** crashed. Demand is starting it again (attempt **1** of \
         **3**).\nhttps://demand.example/servers/s1"
    );
    assert_eq!(sent[0]["allowed_mentions"], json!({ "parse": [] }));
    assert!(sent[1]["content"].as_str().unwrap().contains("stopped trying"));
    // Another server has its own say.
    bench.service.tell(Event::server("s2", What::Crashed { restart: None }));
    assert_eq!(bench.sent(WEBHOOK_PATH, 3).await.len(), 3);
}

#[tokio::test]
async fn a_message_waits_as_long_as_the_service_asks() {
    let bench = Bench::new().await;
    bench.discord().await;
    let later = ResponseTemplate::new(429).set_body_json(json!({ "message": "slow down", "retry_after": 0.8 }));
    let once = Mock::given(method("POST")).and(path(WEBHOOK_PATH)).respond_with(later);
    once.up_to_n_times(1).with_priority(1).mount(&bench.api).await;
    let asked = Instant::now();
    bench.service.tell(Event::server("s1", What::Crashed { restart: None }));
    assert_eq!(bench.sent(WEBHOOK_PATH, 2).await.len(), 2);
    assert!(asked.elapsed() >= Duration::from_millis(800), "tried again after {:?}", asked.elapsed());
}

#[tokio::test]
async fn a_deleted_webhook_is_not_tried_again_until_a_test_gets_through() {
    let bench = Bench::new().await;
    let channel = bench.discord().await;
    let gone = ResponseTemplate::new(404).set_body_json(json!({ "message": "Unknown Webhook", "code": 10015 }));
    let refusing = Mock::given(method("POST")).and(path(WEBHOOK_PATH)).respond_with(gone);
    refusing.up_to_n_times(1).with_priority(1).mount(&bench.api).await;
    bench.service.tell(Event::server("s1", What::Crashed { restart: None }));
    bench.service.tell(Event::server("s2", What::Crashed { restart: None }));
    assert_eq!(bench.sent(WEBHOOK_PATH, 1).await.len(), 1, "the second one finds the channel refused");
    let refused = async || bench.service.own(OWNER, &channel.id).await.unwrap().refused;
    assert_eq!(refused().await, Some(Refusal::WebhookGone));
    bench.service.test(OWNER, &channel.id).await.unwrap();
    assert_eq!(refused().await, None);
}

#[tokio::test]
async fn a_404_that_is_not_discords_does_not_end_a_channel() {
    let bench = Bench::new().await;
    let channel = bench.discord().await;
    let proxy = Mock::given(method("POST")).and(path(WEBHOOK_PATH)).respond_with(ResponseTemplate::new(404));
    proxy.up_to_n_times(1).with_priority(1).mount(&bench.api).await;
    bench.service.tell(Event::server("s1", What::Crashed { restart: None }));
    assert_eq!(bench.sent(WEBHOOK_PATH, 2).await.len(), 2);
    assert_eq!(bench.service.own(OWNER, &channel.id).await.unwrap().refused, None);
}
