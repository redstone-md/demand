//! Watches a spot machine's metadata service for the notice that its cloud takes it back. Nothing is watched
//! until the gateway asks, because on any other machine the metadata address belongs to someone else.

use std::sync::Mutex;
use std::time::Duration;

use demand_protocol::v1::{Preempted, PreemptionWatch};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use tokio::sync::watch;

use crate::log;

/// AWS advises to look every five seconds.
const POLL: Duration = Duration::from_secs(5);
/// The metadata service is on the machine's own host.
const TIMEOUT: Duration = Duration::from_secs(2);
const AWS_ENDPOINT: &str = "http://169.254.169.254";
const AWS_TOKEN_SECONDS: &str = "21600";
const GCP_HOST: &str = "metadata.google.internal";

/// The watcher of this process: started once, it outlives gateway sessions.
pub struct Preemption {
    notice: watch::Sender<Option<Preempted>>,
    watching: Mutex<bool>,
}

impl Default for Preemption {
    fn default() -> Self {
        Self { notice: watch::Sender::new(None), watching: Mutex::new(false) }
    }
}

impl Preemption {
    /// Starts watching what the gateway named; a repeated request changes nothing.
    pub fn watch(&self, source: PreemptionWatch) {
        let source = match source {
            PreemptionWatch::Unspecified => return,
            // The variables the clouds' own tools read, so tests can point the agent elsewhere.
            PreemptionWatch::Aws => {
                Source::Aws { endpoint: variable("AWS_EC2_METADATA_SERVICE_ENDPOINT", AWS_ENDPOINT), token: None }
            }
            PreemptionWatch::Gcp => {
                Source::Gcp { endpoint: format!("http://{}", variable("GCE_METADATA_HOST", GCP_HOST)) }
            }
        };
        let mut watching = self.watching.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if !std::mem::replace(&mut *watching, true) {
            log("spot machine: watching for the cloud taking it back");
            tokio::spawn(poll(source, self.notice.clone()));
        }
    }

    /// The current notice for one session: a new session sees one that already arrived.
    pub fn notices(&self) -> Notices {
        let mut receiver = self.notice.subscribe();
        receiver.mark_changed();
        Notices(receiver)
    }
}

pub struct Notices(watch::Receiver<Option<Preempted>>);

impl Notices {
    /// The next notice; pending forever when none comes.
    pub async fn next(&mut self) -> Preempted {
        loop {
            if self.0.changed().await.is_err() {
                std::future::pending::<()>().await;
            }
            if let Some(notice) = *self.0.borrow_and_update() {
                return notice;
            }
        }
    }
}

enum Source {
    Aws { endpoint: String, token: Option<String> },
    Gcp { endpoint: String },
}

#[derive(Deserialize)]
struct InstanceAction {
    time: String,
}

impl Source {
    async fn look(&mut self, client: &Client) -> reqwest::Result<Option<Preempted>> {
        match self {
            Self::Gcp { endpoint } => {
                let url = format!("{endpoint}/computeMetadata/v1/instance/preempted");
                let answer = client.get(url).header("Metadata-Flavor", "Google").send().await?.error_for_status()?;
                Ok((answer.text().await?.trim() == "TRUE").then_some(Preempted { at: 0 }))
            }
            Self::Aws { endpoint, token } => {
                let session = match token {
                    Some(token) => token.clone(),
                    None => {
                        let request = client
                            .put(format!("{endpoint}/latest/api/token"))
                            .header("X-aws-ec2-metadata-token-ttl-seconds", AWS_TOKEN_SECONDS);
                        let issued = request.send().await?.error_for_status()?.text().await?;
                        token.insert(issued).clone()
                    }
                };
                let answer = client
                    .get(format!("{endpoint}/latest/meta-data/spot/instance-action"))
                    .header("X-aws-ec2-metadata-token", session)
                    .send()
                    .await?;
                match answer.status() {
                    StatusCode::NOT_FOUND => Ok(None),
                    StatusCode::UNAUTHORIZED => {
                        // The token ran out; the next look asks for another.
                        *token = None;
                        Ok(None)
                    }
                    _ => {
                        let body = answer.error_for_status()?.text().await?;
                        let action = serde_json::from_str::<InstanceAction>(&body).ok();
                        let at = action.and_then(|action| unix_seconds(&action.time)).unwrap_or_default();
                        Ok(Some(Preempted { at }))
                    }
                }
            }
        }
    }
}

async fn poll(mut source: Source, notice: watch::Sender<Option<Preempted>>) {
    // The metadata service must be asked directly, never through a proxy.
    let client = match Client::builder().no_proxy().timeout(TIMEOUT).build() {
        Ok(client) => client,
        Err(error) => return log(&format!("cannot watch for the cloud taking the machine back: {error}")),
    };
    let mut failing = false;
    loop {
        match source.look(&client).await {
            Ok(found) => {
                failing = false;
                let new = notice.send_if_modified(|known| {
                    let changed = *known != found;
                    *known = found;
                    changed
                });
                if new && found.is_some() {
                    log("the cloud takes this machine back in about two minutes");
                }
            }
            // Once per outage: every five seconds would bury the log.
            Err(error) if !failing => {
                failing = true;
                log(&format!("the metadata service does not answer: {error}"));
            }
            Err(_) => {}
        }
        tokio::time::sleep(POLL).await;
    }
}

fn variable(name: &str, default: &str) -> String {
    let value = std::env::var(name).ok().filter(|value| !value.trim().is_empty());
    value.map_or_else(|| default.to_owned(), |value| value.trim_end_matches('/').to_owned())
}

fn unix_seconds(time: &str) -> Option<i64> {
    use time::format_description::well_known::Rfc3339;
    time::OffsetDateTime::parse(time, &Rfc3339).ok().map(time::OffsetDateTime::unix_timestamp)
}
