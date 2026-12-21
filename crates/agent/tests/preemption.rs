//! The watch for a spot machine being taken back, against fake metadata services.

use std::time::Duration;

use demand_agent::preemption::Preemption;
use demand_protocol::v1::PreemptionWatch;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ACTION: &str = "/latest/meta-data/spot/instance-action";

/// One test, because the endpoints come from process-wide variables.
#[tokio::test]
async fn a_notice_reaches_the_session_and_every_later_one() {
    let unwatched = Preemption::default();
    unwatched.watch(PreemptionWatch::Unspecified);
    let aws = MockServer::start().await;
    Mock::given(method("PUT")).and(path("/latest/api/token")).respond_with(text(200, "tok")).mount(&aws).await;
    let token = || header("X-aws-ec2-metadata-token", "tok");
    Mock::given(path(ACTION)).and(token()).respond_with(text(404, "")).up_to_n_times(1).mount(&aws).await;
    let notice = r#"{"action":"stop","time":"2027-01-05T08:22:00Z"}"#;
    Mock::given(path(ACTION)).and(token()).respond_with(text(200, notice)).mount(&aws).await;
    let gcp = MockServer::start().await;
    Mock::given(path("/computeMetadata/v1/instance/preempted"))
        .and(header("Metadata-Flavor", "Google"))
        .respond_with(text(200, "TRUE\n"))
        .mount(&gcp)
        .await;
    // SAFETY: this binary has one test, which has started no other task that reads them.
    unsafe {
        std::env::set_var("AWS_EC2_METADATA_SERVICE_ENDPOINT", aws.uri());
        std::env::set_var("GCE_METADATA_HOST", gcp.address().to_string());
    }
    for (source, at) in [(PreemptionWatch::Aws, 1_799_137_320), (PreemptionWatch::Gcp, 0)] {
        let preemption = Preemption::default();
        let mut session = preemption.notices();
        preemption.watch(source);
        assert_eq!(wait(&mut session).await, Some(at));
        assert_eq!(wait(&mut preemption.notices()).await, Some(at), "a session after a reconnect hears it too");
        assert_eq!(tokio::time::timeout(Duration::from_millis(50), session.next()).await.ok(), None);
    }
    let silent = tokio::time::timeout(Duration::from_millis(50), async { unwatched.notices().next().await });
    assert!(silent.await.is_err(), "a machine that is not spot asks nothing");
}

fn text(status: u16, body: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_string(body)
}

async fn wait(notices: &mut demand_agent::preemption::Notices) -> Option<i64> {
    tokio::time::timeout(Duration::from_secs(10), notices.next()).await.ok().map(|notice| notice.at)
}
