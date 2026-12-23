//! Machines that go away and come back, and servers that players wake.

use std::time::Duration;

use serde_json::Value;

use super::{Bench, WEBHOOK_PATH};
use crate::machines::application::AgentObserver;
use crate::machines::domain::RunPhase;
use crate::notifications::domain::EventKind;

impl Bench {
    fn report(&self, server: &str, phase: RunPhase) {
        self.world.phases.lock().unwrap().insert(server.into(), phase);
        self.service.phase_changed("m1", server);
    }
}

fn text(body: &Value) -> &str {
    body["content"].as_str().unwrap()
}

#[tokio::test]
async fn only_a_machine_that_stays_away_from_its_servers_is_reported_and_its_return_too() {
    let bench = Bench::new().await;
    bench.discord().await;
    // Nothing runs on it: its owner may switch it off.
    bench.service.session_ready("m1");
    bench.service.session_ended("m1");
    bench.service.session_ready("m1");
    bench.report("s1", RunPhase::Online);
    // A blip.
    bench.service.session_ended("m1");
    tokio::time::sleep(Duration::from_millis(100)).await;
    bench.service.session_ready("m1");
    bench.report("s1", RunPhase::Online);
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(bench.sent(WEBHOOK_PATH, 0).await.len(), 0);

    bench.service.session_ended("m1");
    let sent = bench.sent(WEBHOOK_PATH, 1).await;
    assert_eq!(sent.len(), 1);
    assert!(text(&sent[0]).starts_with("The machine **Home PC** has been offline"), "{sent:?}");
    bench.service.session_ready("m1");
    let sent = bench.sent(WEBHOOK_PATH, 2).await;
    assert!(text(&sent[1]).starts_with("The machine **Home PC** is online again."), "{sent:?}");
}

#[tokio::test]
async fn a_server_a_player_woke_is_announced_and_told_ready_once_where_it_is_wanted() {
    let bench = Bench::new().await;
    let channel = bench.discord().await;
    bench.service.player_woke("s0");
    assert_eq!(bench.sent(WEBHOOK_PATH, 0).await.len(), 0, "off until the owner turns it on");
    bench.want(&channel, &[EventKind::PlayerJoined, EventKind::ServerReady]).await;
    bench.service.player_woke("s1");
    bench.sent(WEBHOOK_PATH, 1).await;
    bench.report("s1", RunPhase::Starting);
    bench.report("s1", RunPhase::Online);
    // One started by hand, and an agent that repeats itself.
    bench.report("s2", RunPhase::Online);
    bench.report("s1", RunPhase::Online);
    let sent = bench.sent(WEBHOOK_PATH, 2).await;
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(text(&sent[0]).starts_with("Somebody wants to play"));
    assert!(text(&sent[1]).contains("is ready to play"));
}
