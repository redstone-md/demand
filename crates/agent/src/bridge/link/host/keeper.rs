//! One link to a bridge, kept open: dial, serve the streams the bridge opens, and dial again with jittered
//! backoff when it drops, so many game machines do not reconnect in step after a bridge restarts.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use futures_util::StreamExt;
use rand::Rng;
use rustls_pki_types::ServerName;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_yamux::Session;

use super::super::tls::{Credentials, connector};
use super::super::wire::{ACCEPTED, HELLO};
use super::super::{DRAIN, DRAIN_CHECK, session_config};
use super::{Controls, Dial, Targets, stream};
use crate::log;

const FIRST_RETRY: Duration = Duration::from_secs(1);
const LAST_RETRY: Duration = Duration::from_secs(30);
const DIAL_TIMEOUT: Duration = Duration::from_secs(10);

/// How a link ended.
enum Ended {
    /// The bridge or the network closed it: dial again.
    Closed,
    /// It is no longer wanted and its streams are done.
    Stopped,
}

pub(super) struct Keeper {
    dial: Dial,
    targets: Targets,
    controls: Controls,
    credentials: Credentials,
}

impl Keeper {
    pub fn new(dial: Dial, targets: Targets, controls: Controls, credentials: Credentials) -> Self {
        Self { dial, targets, controls, credentials }
    }

    /// Keeps the link open until `stop` turns true or its sender is dropped.
    pub async fn run(self, mut stop: watch::Receiver<bool>) {
        let mut failures = 0;
        loop {
            let started = Instant::now();
            match self.serve(&mut stop).await {
                Ok(Ended::Stopped) => return,
                Ok(Ended::Closed) => log(&format!("bridge: link to {} closed", self.dial.address)),
                Err(error) => log(&format!("bridge: link to {}: {error:#}", self.dial.address)),
            }
            if started.elapsed() > LAST_RETRY {
                failures = 0;
            }
            let delay = backoff(failures);
            failures = failures.saturating_add(1);
            tokio::select! {
                () = tokio::time::sleep(delay) => {}
                changed = stop.changed() => if changed.is_err() || *stop.borrow() { return },
            }
        }
    }

    /// One link, until it drops or is drained.
    async fn serve(&self, stop: &mut watch::Receiver<bool>) -> Result<Ended> {
        if *stop.borrow() {
            return Ok(Ended::Stopped);
        }
        let tls = self.connect().await?;
        log(&format!("bridge: link up to {}", self.dial.address));
        let mut session = Session::new_client(tls, session_config());
        let mut open = Some(self.controls.add(session.control()));
        let active = Arc::new(AtomicUsize::new(0));
        let mut draining: Option<Instant> = None;
        loop {
            tokio::select! {
                next = session.next() => match next {
                    // A draining link takes no new streams; the bridge tries another link.
                    Some(Ok(stream)) if draining.is_some() => drop(stream),
                    Some(Ok(stream)) => {
                        let guard = Active::new(&active);
                        let targets = self.targets.clone();
                        tokio::spawn(async move {
                            stream::serve(stream, targets).await;
                            drop(guard);
                        });
                    }
                    Some(Err(error)) => return Err(error).context("the link failed"),
                    None => return Ok(Ended::Closed),
                },
                changed = stop.changed(), if draining.is_none() => {
                    if changed.is_err() || *stop.borrow() {
                        draining = Some(Instant::now() + DRAIN);
                        // Nothing leaves over it from now on. What does is not waited for: Steam signs in again.
                        open.take();
                    }
                }
                () = tokio::time::sleep(DRAIN_CHECK), if draining.is_some() => {
                    if active.load(Ordering::Relaxed) == 0 || draining.is_some_and(|until| Instant::now() >= until) {
                        return Ok(Ended::Stopped);
                    }
                }
            }
        }
    }

    async fn connect(&self) -> Result<tokio_rustls::client::TlsStream<TcpStream>> {
        let connector = connector(&self.credentials)?;
        let name = ServerName::try_from(self.dial.name.clone()).context("the bridge name is not a DNS name")?;
        let dialled = tokio::time::timeout(DIAL_TIMEOUT, async {
            let stream = TcpStream::connect(self.dial.address.as_str()).await?;
            stream.set_nodelay(true)?;
            let mut tls = connector.connect(name, stream).await?;
            tls.write_all(HELLO).await?;
            tls.flush().await?;
            let answer = tls.read_u8().await?;
            Ok::<_, std::io::Error>((tls, answer))
        })
        .await
        .context("the bridge did not answer in time")?;
        let (tls, answer) = dialled.with_context(|| format!("cannot reach the bridge at {}", self.dial.address))?;
        if answer != ACCEPTED {
            bail!("the bridge refused the link");
        }
        Ok(tls)
    }
}

/// Doubles from one second up to thirty, then takes a random point in its upper half.
fn backoff(failures: u32) -> Duration {
    let ceiling = FIRST_RETRY.saturating_mul(1 << failures.min(5)).min(LAST_RETRY);
    rand::rng().random_range(ceiling / 2..=ceiling)
}

/// Counts a stream as open on its link until dropped, for draining.
struct Active(Arc<AtomicUsize>);

impl Active {
    fn new(count: &Arc<AtomicUsize>) -> Self {
        count.fetch_add(1, Ordering::Relaxed);
        Self(count.clone())
    }
}

impl Drop for Active {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}
