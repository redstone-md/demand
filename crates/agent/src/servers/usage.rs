//! What each running server uses: processor, memory, network and disk every few seconds, and the size of its files
//! every minute. Only the newest sample is kept, so nothing piles up while the gateway is away.

use std::path::PathBuf;
use std::time::Duration;

use cap_std::ambient_authority;
use cap_std::fs::Dir;
use demand_protocol::v1::ServerUsage;
use tokio::sync::watch;
use tokio::time::{Instant, sleep};

use super::docker::Counters;
use super::trees::{Measure, add};
use super::{Supervisor, lock};
use crate::session::log;

pub const EVERY: Duration = Duration::from_secs(3);
/// Between two measurements of a server's files.
const WEIGH_EVERY: Duration = Duration::from_secs(60);
/// A folder that takes long to measure is measured less often, so that it costs at most a twentieth of the time.
const WEIGH_SHARE: u32 = 20;

impl Supervisor {
    /// Measures a server until the caller aborts it, when the server's process exits.
    pub(super) async fn meter(self, id: String) {
        let Ok(data) = self.data(&id) else { return };
        let (weighed, size) = watch::channel(None);
        tokio::join!(weigh(data, weighed), self.sample(&id, size));
    }

    /// Forgets the sample of a server that ended.
    pub(super) fn unmeter(&self, id: &str) {
        lock(&self.inner.usages).remove(id);
    }

    /// The samples taken since the last call.
    pub fn usages(&self) -> Vec<ServerUsage> {
        lock(&self.inner.usages).drain().map(|(_, usage)| usage).collect()
    }

    async fn sample(&self, id: &str, size: watch::Receiver<Option<u64>>) {
        let Some(runtime) = &self.inner.runtime else { return };
        let mut before: Option<(Instant, Counters)> = None;
        let mut failing = false;
        loop {
            match runtime.counters(id).await {
                Ok(counters) => {
                    failing = false;
                    let at = Instant::now();
                    if let Some((then, earlier)) = before.replace((at, counters)) {
                        let mut usage = usage(&earlier, &counters, at - then);
                        id.clone_into(&mut usage.server_id);
                        usage.disk_bytes = *size.borrow();
                        lock(&self.inner.usages).insert(id.to_owned(), usage);
                    }
                }
                Err(error) => {
                    before = None;
                    // One still waiting for the gateway would arrive as a current one.
                    self.unmeter(id);
                    // Logged once per outage; the panel sees that no samples come.
                    if !failing {
                        log(&format!("server {id}: cannot measure what it uses: {error:#}"));
                    }
                    failing = true;
                }
            }
            sleep(EVERY).await;
        }
    }
}

/// Rates between two samples. Counters that went back belong to a container started again, and count as nothing.
fn usage(before: &Counters, now: &Counters, passed: Duration) -> ServerUsage {
    let seconds = passed.as_secs_f64().max(0.001);
    let rate = |before: u64, now: u64| now.saturating_sub(before) as f64 / seconds;
    let disk = before.disk.zip(now.disk);
    ServerUsage {
        cpus: (rate(before.cpu_nanoseconds, now.cpu_nanoseconds) / 1e9) as f32,
        memory_bytes: now.memory_bytes,
        memory_limit_bytes: now.memory_limit_bytes,
        received_per_second: rate(before.received, now.received) as u64,
        sent_per_second: rate(before.sent, now.sent) as u64,
        read_per_second: disk.map(|(before, now)| rate(before.0, now.0) as u64),
        written_per_second: disk.map(|(before, now)| rate(before.1, now.1) as u64),
        ..ServerUsage::default()
    }
}

/// Measures the server's files again and again.
async fn weigh(data: PathBuf, weighed: watch::Sender<Option<u64>>) {
    loop {
        let started = Instant::now();
        let folder = data.clone();
        let size = tokio::task::spawn_blocking(move || {
            let mut total = Measure::default();
            add(&Dir::open_ambient_dir(folder, ambient_authority())?, &mut total, 0)?;
            std::io::Result::Ok(total.bytes)
        });
        // A folder that cannot be read keeps its last size.
        if let Ok(Ok(bytes)) = size.await {
            weighed.send_replace(Some(bytes));
        }
        sleep(WEIGH_EVERY.max(started.elapsed() * WEIGH_SHARE)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_are_per_second_and_never_negative() {
        let before = Counters { cpu_nanoseconds: 1_000_000_000, received: 1000, sent: 500, ..Counters::default() };
        let now = Counters {
            cpu_nanoseconds: 4_000_000_000,
            memory_bytes: 7,
            received: 3000,
            sent: 100,
            disk: Some((10, 10)),
            ..Counters::default()
        };
        let found = usage(&before, &now, Duration::from_secs(2));
        assert_eq!((found.cpus, found.memory_bytes), (1.5, 7));
        assert_eq!((found.received_per_second, found.sent_per_second), (1000, 0));
        // One sample alone says nothing about the speed of the disk.
        assert_eq!(found.read_per_second, None);
        let later = Counters { disk: Some((30, 10)), ..now };
        let found = usage(&now, &later, Duration::from_secs(2));
        assert_eq!((found.read_per_second, found.written_per_second), (Some(10), Some(0)));
    }
}
