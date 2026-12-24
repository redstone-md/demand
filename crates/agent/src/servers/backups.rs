//! Backup requests: each runs `demand-agent backup-worker` for one stopped server and forwards its updates
//! to the gateway. While it runs, the server cannot start.

use std::collections::HashSet;
use std::collections::hash_map::Entry;
use std::process::Stdio;

use anyhow::{Context, Result, bail};
use demand_protocol::v1::{
    BackupRequest, BackupToken, BackupUpdate, ServerPhase, agent_message, backup_request, backup_update,
};
use prost::Message;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc;

use super::{Supervisor, lock};

/// A frame is a progress update or a snapshot list; anything larger is a broken worker.
const MAX_FRAME: u32 = 8 << 20;

impl Supervisor {
    pub fn backup(&self, request: BackupRequest) {
        if matches!(request.op, Some(backup_request::Op::CheckSnapshot(_))) {
            return self.check_snapshot(request);
        }
        let supervisor = self.clone();
        tokio::spawn(async move {
            let id = request.request_id;
            let server = request.server_id.clone();
            let result = match supervisor.claim(&request) {
                Ok(claimed) => {
                    if claimed {
                        supervisor.inner.checks.ended(&server).await;
                    }
                    let result = supervisor.run_worker(request).await;
                    if claimed {
                        lock(&supervisor.inner.backups).remove(&server);
                    }
                    result
                }
                Err(error) => Err(error),
            };
            if let Err(error) = result {
                supervisor.backup_update(id, backup_update::Body::Error(format!("{error:#}")));
            }
        });
    }

    /// Hands a fresh drive token to the worker of its request; a token for a request that ended is dropped.
    pub fn backup_token(&self, token: BackupToken) {
        if let Some(worker) = lock(&self.inner.tokens).get(&token.request_id) {
            let _ = worker.send(token.access_token);
        }
    }

    /// Marks a start under way, checked under the same lock as `claim`, so a backup and a start of one
    /// server never overlap; the mark goes when the returned guard drops.
    pub(super) fn launch(&self, id: &str) -> Result<Launch> {
        let backups = lock(&self.inner.backups);
        if backups.contains(id) {
            bail!("a backup, restore or copy of this server is running; start it when it ends");
        }
        *lock(&self.inner.launching).entry(id.to_owned()).or_default() += 1;
        self.inner.checks.give_way(id);
        Ok(Launch { supervisor: self.clone(), id: id.to_owned() })
    }

    /// Keeps starts and backups of the server away while files move, until the guard drops.
    pub(super) fn reserve(&self, id: &str) -> Result<Reserved> {
        let mut backups = lock(&self.inner.backups);
        if lock(&self.inner.launching).contains_key(id) {
            bail!("the server is starting");
        }
        if !backups.insert(id.to_owned()) {
            bail!("a backup or restore of this server is running");
        }
        self.inner.checks.give_way(id);
        Ok(Reserved { supervisor: self.clone(), id: id.to_owned() })
    }

    /// Marks the server busy, unless the request only reads the storage, which is safe beside a job;
    /// refused while the server runs or another request holds it. Returns whether it was marked.
    fn claim(&self, request: &BackupRequest) -> Result<bool> {
        if matches!(request.op, Some(backup_request::Op::Check(_) | backup_request::Op::List(_))) {
            return Ok(false);
        }
        self.claim_server(&request.server_id)?;
        if matches!(request.op, Some(backup_request::Op::Restore(_))) {
            self.revive(&request.server_id);
        }
        Ok(true)
    }

    /// Marks a server at rest as busy with a backup, a restore or a copy.
    pub(super) fn claim_server(&self, id: &str) -> Result<()> {
        self.data(id)?;
        let mut backups = lock(&self.inner.backups);
        self.at_rest(&backups, id)?;
        backups.insert(id.to_owned());
        self.inner.checks.give_way(id);
        Ok(())
    }

    /// Refuses while the server runs, starts or is held by one of `backups`, which the caller keeps locked.
    pub(super) fn at_rest(&self, backups: &HashSet<String>, id: &str) -> Result<()> {
        if backups.contains(id) || lock(&self.inner.reading).contains(id) {
            bail!(demand_protocol::FILES_BUSY);
        }
        if lock(&self.inner.launching).contains_key(id) {
            bail!("the server is starting");
        }
        if matches!(
            self.phase(id),
            Some(ServerPhase::Installing | ServerPhase::Starting | ServerPhase::Online | ServerPhase::Stopping)
        ) {
            bail!("stop the server first");
        }
        Ok(())
    }

    pub(super) async fn run_worker(&self, request: BackupRequest) -> Result<()> {
        let exe = match &self.inner.worker {
            Some(worker) => worker.clone(),
            None => std::env::current_exe().context("cannot find the agent binary")?,
        };
        let mut child = tokio::process::Command::new(exe)
            .arg("backup-worker")
            .arg("--servers")
            .arg(&self.inner.root)
            .arg("--cache")
            .arg(&self.inner.cache)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .context("cannot start the backup worker")?;
        // The request, then fresh tokens until the worker ends; each as a length and the encoded message.
        let mut stdin = child.stdin.take().context("the backup worker has no input")?;
        write_frame(&mut stdin, &request.encode_to_vec()).await?;
        let (tokens, mut fresh) = mpsc::unbounded_channel();
        let request_id = request.request_id;
        lock(&self.inner.tokens).insert(request_id, tokens.clone());
        let _forget = Forget { supervisor: self.clone(), request_id, own: tokens };
        tokio::spawn(async move {
            while let Some(access_token) = fresh.recv().await {
                let frame = BackupToken { request_id, access_token }.encode_to_vec();
                if write_frame(&mut stdin, &frame).await.is_err() {
                    break;
                }
            }
        });
        let mut stdout = child.stdout.take().context("the backup worker has no output")?;
        let mut finished = false;
        while let Ok(size) = stdout.read_u32().await {
            if size > MAX_FRAME {
                bail!("the backup worker sent a frame of {size} bytes");
            }
            let mut frame = vec![0; size as usize];
            stdout.read_exact(&mut frame).await?;
            let update = BackupUpdate::decode(frame.as_slice())?;
            finished = !matches!(update.body, Some(backup_update::Body::Progress(_)));
            let _ = self.inner.updates.send(agent_message::Body::BackupUpdate(update));
        }
        let status = child.wait().await?;
        if !finished {
            bail!("the backup worker stopped early ({status})");
        }
        Ok(())
    }

    pub(super) fn backup_update(&self, request_id: u64, body: backup_update::Body) {
        let update = BackupUpdate { request_id, body: Some(body) };
        let _ = self.inner.updates.send(agent_message::Body::BackupUpdate(update));
    }
}

async fn write_frame(input: &mut tokio::process::ChildStdin, frame: &[u8]) -> std::io::Result<()> {
    input.write_u32(frame.len() as u32).await?;
    input.write_all(frame).await?;
    input.flush().await
}

/// Stops routing tokens to a worker once it ended; dropping the sender closes the worker's input. A restarted
/// control plane can reuse a request id, so only this worker's own route is removed.
struct Forget {
    supervisor: Supervisor,
    request_id: u64,
    own: mpsc::UnboundedSender<String>,
}

impl Drop for Forget {
    fn drop(&mut self) {
        let mut tokens = lock(&self.supervisor.inner.tokens);
        if tokens.get(&self.request_id).is_some_and(|route| route.same_channel(&self.own)) {
            tokens.remove(&self.request_id);
        }
    }
}

/// A start under way; see [`Supervisor::launch`].
pub(super) struct Launch {
    supervisor: Supervisor,
    id: String,
}

impl Drop for Launch {
    fn drop(&mut self) {
        if let Entry::Occupied(mut starts) = lock(&self.supervisor.inner.launching).entry(std::mem::take(&mut self.id))
        {
            *starts.get_mut() -= 1;
            if *starts.get() == 0 {
                starts.remove();
            }
        }
    }
}

/// Files moving; see [`Supervisor::reserve`].
pub(super) struct Reserved {
    supervisor: Supervisor,
    id: String,
}

impl Drop for Reserved {
    fn drop(&mut self) {
        lock(&self.supervisor.inner.backups).remove(&self.id);
    }
}
