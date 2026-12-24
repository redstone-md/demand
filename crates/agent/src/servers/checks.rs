//! Checks of backups, one at a time on this machine. A check holds nothing: it only reads the storage and writes a
//! folder of its own, so whatever else wants the server goes ahead at once and the check ends.

use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Result, bail};
use demand_protocol::v1::{BackupRequest, CheckPostponed, backup_update, check_postponed::Reason};
use tokio::sync::watch;

use super::{Supervisor, lock};
use crate::session::log;

/// A killed worker may still finish a write, which puts a file into a folder being deleted.
const DISCARD_TRIES: u32 = 20;
const DISCARD_PAUSE: Duration = Duration::from_millis(250);

#[derive(Default)]
pub(super) struct Checks {
    running: Mutex<Option<Running>>,
}

struct Running {
    /// Empty while the folders of earlier checks are deleted.
    server: String,
    /// Turns true when the check has to end.
    ends: watch::Sender<bool>,
}

impl Checks {
    /// Ends the check of server `id`, if one runs, without waiting for it.
    pub(super) fn give_way(&self, id: &str) {
        if let Some(running) = lock(&self.running).as_ref().filter(|running| running.server == id) {
            running.ends.send_replace(true);
        }
    }

    /// Waits until no check of server `id` runs and its folder is gone.
    pub(super) async fn ended(&self, id: &str) {
        let running = lock(&self.running).as_ref().filter(|running| running.server == id).map(|run| run.ends.clone());
        if let Some(ends) = running {
            ends.closed().await;
        }
    }

    fn begin(&self, id: &str) -> Result<watch::Receiver<bool>> {
        let mut running = lock(&self.running);
        if running.is_some() {
            bail!("Another backup is being checked on this machine; try again when it ends.");
        }
        let (ends, ended) = watch::channel(false);
        *running = Some(Running { server: id.to_owned(), ends });
        Ok(ended)
    }

    /// The check that `ended` belongs to is over.
    fn finish(&self, ended: watch::Receiver<bool>) {
        *lock(&self.running) = None;
        drop(ended);
    }
}

impl Supervisor {
    pub(super) fn check_snapshot(&self, request: BackupRequest) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            let (request_id, server) = (request.request_id, request.server_id.clone());
            let mut ends = match supervisor.claim_check(&server) {
                Ok(ends) => ends,
                Err(error) => {
                    return supervisor.backup_update(request_id, backup_update::Body::Error(format!("{error:#}")));
                }
            };
            // Dropping the worker's future kills the worker.
            let result = tokio::select! {
                biased;
                _ = ends.wait_for(|ends| *ends) => None,
                result = supervisor.run_worker(request) => Some(result),
            };
            match result {
                Some(Ok(())) => {}
                Some(Err(error)) => {
                    supervisor.backup_update(request_id, backup_update::Body::Error(format!("{error:#}")));
                }
                None => {
                    let postponed = CheckPostponed { reason: Reason::GaveWay.into(), ..CheckPostponed::default() };
                    supervisor.backup_update(request_id, backup_update::Body::CheckPostponed(postponed));
                }
            }
            supervisor.discard_trial(&server).await;
            supervisor.inner.checks.finish(ends);
        });
    }

    /// Begins a check of a server at rest. The lock on the backups orders it against starts and other jobs: each of
    /// them either sees the check and ends it, or is seen here.
    fn claim_check(&self, id: &str) -> Result<watch::Receiver<bool>> {
        self.data(id)?;
        let backups = lock(&self.inner.backups);
        self.at_rest(&backups, id)?;
        self.inner.checks.begin(id)
    }

    /// Deletes what a killed worker left; one that ended by itself left nothing.
    async fn discard_trial(&self, id: &str) {
        let Ok(data) = self.data(id) else { return };
        for attempt in 1..=DISCARD_TRIES {
            let folder = data.clone();
            let discarded = tokio::task::spawn_blocking(move || demand_agent::backup::discard_trial(&folder)).await;
            match discarded.map_err(anyhow::Error::from).flatten() {
                Ok(()) => return,
                Err(error) if attempt == DISCARD_TRIES => log(&format!("server {id}: {error:#}")),
                Err(_) => tokio::time::sleep(DISCARD_PAUSE).await,
            }
        }
    }

    /// Deletes what checks left when an earlier agent ended; no check begins before that is done.
    pub(super) fn sweep_checks(&self) {
        let Ok(ends) = self.inner.checks.begin("") else { return };
        let supervisor = self.clone();
        tokio::task::spawn_blocking(move || {
            if let Err(error) = demand_agent::backup::sweep_trials(&supervisor.inner.root) {
                log(&format!("cannot delete the folder of an earlier backup check: {error:#}"));
            }
            supervisor.inner.checks.finish(ends);
        });
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;
    use std::sync::Arc;
    use std::time::Instant;

    use demand_agent::bridge::proxy::ProxiedPorts;
    use demand_protocol::v1::{CheckSnapshot, ServerPhase, ServerSpec, agent_message, backup_request};
    use tokio::sync::mpsc;

    use super::super::{Inner, Supervisor};
    use super::*;

    /// A worker that fills the check's folder until it is killed.
    const WORKER: &str =
        "#!/bin/sh\nmkdir -p \"$3/s1.checking\"\nwhile :; do echo x >> \"$3/s1.checking/file\"; done\n";

    async fn until(what: &str, holds: impl Fn() -> bool) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !holds() {
            assert!(Instant::now() < deadline, "{what}");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    async fn next(receiver: &mut mpsc::UnboundedReceiver<agent_message::Body>) -> agent_message::Body {
        tokio::time::timeout(Duration::from_secs(5), receiver.recv()).await.expect("in time").expect("an update")
    }

    fn supervisor(root: &Path) -> (Supervisor, mpsc::UnboundedReceiver<agent_message::Body>) {
        std::fs::create_dir_all(root.join("servers/s1")).unwrap();
        let worker = root.join("worker");
        std::fs::write(&worker, WORKER).unwrap();
        std::fs::set_permissions(&worker, PermissionsExt::from_mode(0o755)).unwrap();
        let (updates, receiver) = mpsc::unbounded_channel();
        let mut inner = Inner::new(None, root, updates, mpsc::channel(1).0, ProxiedPorts::default());
        inner.worker = Some(worker);
        (Supervisor { inner: Arc::new(inner) }, receiver)
    }

    #[tokio::test]
    async fn a_start_goes_ahead_at_once_and_ends_the_check() {
        let root = std::env::temp_dir().join(format!("demand-checks-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (supervisor, mut updates) = supervisor(&root);
        let folder = root.join("servers/s1.checking");
        // Left by an agent that was killed.
        std::fs::create_dir_all(folder.join("world")).unwrap();
        supervisor.sweep_checks();
        until("the old folder goes", || !folder.exists() && lock(&supervisor.inner.checks.running).is_none()).await;

        let op = Some(backup_request::Op::CheckSnapshot(CheckSnapshot {}));
        supervisor.backup(BackupRequest { request_id: 5, server_id: "s1".into(), op, ..BackupRequest::default() });
        until("the check runs", || folder.join("file").exists()).await;

        let asked = Instant::now();
        supervisor.start(ServerSpec { id: "s1".into(), ..ServerSpec::default() });
        let launch = supervisor.launch("s1");
        assert!(launch.is_ok(), "a check never refuses a start");
        let (mut phase, mut postponed) = (None, None);
        while phase.is_none() || postponed.is_none() {
            match next(&mut updates).await {
                agent_message::Body::ServerStatus(status) => phase = Some(status.phase()),
                agent_message::Body::BackupUpdate(update) => postponed = update.body,
                _ => {}
            }
        }
        assert!(asked.elapsed() < Duration::from_secs(1), "the start waited {:?}", asked.elapsed());
        // Without a container runtime a start that was let through fails there.
        assert_eq!(phase, Some(ServerPhase::Failed));
        let Some(backup_update::Body::CheckPostponed(postponed)) = postponed else { panic!("got {postponed:?}") };
        assert_eq!(postponed.reason(), Reason::GaveWay);
        until("the folder goes", || !folder.exists()).await;
        assert!(root.join("servers/s1").is_dir(), "the live data stays");
        drop(launch);
        let _ = std::fs::remove_dir_all(&root);
    }
}
