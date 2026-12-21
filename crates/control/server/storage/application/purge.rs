//! Deleting a server's repository together with the server. A machine of the owner does it, straight against
//! the storage, and the server goes only once nothing is left there.

use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::{DeleteRepository, Feature, backup_request};
use voltrs::log;
use voltrs::prelude::*;

use super::runner::BUSY;
use super::{BackupJobKind, BackupServer, StorageService};
use crate::storage::domain::{StorageKind, StorageTarget};

/// How long the question before a deletion waits for the agent to count the snapshots.
const COUNT_TIMEOUT: Duration = Duration::from_secs(10);

/// The backups a deleted server would leave behind.
#[model]
#[derive(Clone, Debug)]
pub struct StoredBackups {
    /// The storage's name.
    pub storage: String,
    pub kind: StorageKind,
    /// `None` when the list is not known now.
    pub snapshots: Option<u32>,
    pub bytes: Option<u64>,
    /// Why they cannot be deleted now.
    pub blocked: Option<PurgeBlock>,
}

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PurgeBlock {
    /// The server runs.
    Running,
    /// A local folder is on the server's machine, and that machine is offline.
    MachineOffline,
    /// A local folder is on the machine the server had, and it has none now.
    NoMachine,
    /// None of the owner's machines is online.
    NoneOnline,
    /// The agent that would do it is too old.
    AgentOutdated,
}

impl PurgeBlock {
    fn message(self) -> &'static str {
        match self {
            Self::Running => "Stop the server first, then delete it with its backups.",
            Self::MachineOffline => {
                "The backups are on this server's machine, and it is offline. Nothing was deleted; start the machine and try again."
            }
            Self::NoMachine => {
                "The backups are in a folder of the machine this server ran on, and it has no machine now. Nothing was deleted."
            }
            Self::NoneOnline => {
                "One of your machines has to delete the backups, and none is online. Nothing was deleted; start one and try again."
            }
            Self::AgentOutdated => {
                "The agent on the machine is too old to delete backups. Nothing was deleted; update it and try again."
            }
        }
    }
}

impl From<PurgeBlock> for Error {
    fn from(block: PurgeBlock) -> Self {
        Error::bad_request(block.message())
    }
}

/// A machine that could delete the repository.
struct Candidate {
    id: String,
    online: bool,
    capable: bool,
}

/// The machine that deletes the repository: the server's own when it can, since a local folder is only there;
/// any other of the owner's for storage in a cloud.
fn performer(kind: StorageKind, own: Option<&str>, fleet: &[Candidate]) -> std::result::Result<String, PurgeBlock> {
    let own = fleet.iter().find(|machine| Some(machine.id.as_str()) == own);
    let able = |machine: &&Candidate| machine.online && machine.capable;
    if kind == StorageKind::Local {
        let own = own.ok_or(PurgeBlock::NoMachine)?;
        return match own.online {
            false => Err(PurgeBlock::MachineOffline),
            true => Some(own).filter(able).map(|machine| machine.id.clone()).ok_or(PurgeBlock::AgentOutdated),
        };
    }
    let chosen = own.filter(able).or_else(|| fleet.iter().find(able));
    let missing =
        if fleet.iter().any(|machine| machine.online) { PurgeBlock::AgentOutdated } else { PurgeBlock::NoneOnline };
    chosen.map(|machine| machine.id.clone()).ok_or(missing)
}

/// A repository that is gone, and whose server is about to be: until `end`, the server counts as busy, so
/// nothing starts it and writes a new one.
pub struct Purged {
    storage: Arc<StorageService>,
    server_id: String,
    job: u64,
}

impl Purged {
    /// `deleted` is how the deletion of the server itself ended.
    pub async fn end(self, deleted: &Result<()>) {
        if deleted.is_ok()
            && let Err(error) = self.storage.policies.delete(&self.server_id).await
        {
            log::warn(&format!("server {}: backup settings kept: {}", self.server_id, error.message()));
        }
        self.storage.jobs.finish(self.job, deleted);
    }
}

impl StorageService {
    /// The server's backups for the question before its deletion; `None` when it backs up nowhere.
    pub async fn stored_backups(&self, server: &BackupServer, running: bool) -> Result<Option<StoredBackups>> {
        let Some(target) = self.target_in_use(server).await? else { return Ok(None) };
        let blocked = if running { Some(PurgeBlock::Running) } else { self.performer(&target, server).await?.err() };
        let list = match self.snapshots.lists.get(&server.id) {
            None if server.machine_id.is_some() => {
                let asked = tokio::time::timeout(COUNT_TIMEOUT, self.snapshots(server, false)).await;
                asked.ok().and_then(Result::ok).flatten()
            }
            known => known,
        };
        Ok(Some(StoredBackups {
            storage: target.name,
            kind: target.kind,
            snapshots: list.map(|list| list.len() as u32),
            bytes: self.usage.of(&target.id, &server.id).await?,
            blocked,
        }))
    }

    /// Deletes the server's repository and waits for it; `None` when it backs up nowhere. After an error the
    /// server must stay: some or all of its backups are still there.
    pub async fn purge(&self, server: &BackupServer) -> Result<Option<Purged>> {
        let Some(target) = self.target_in_use(server).await? else { return Ok(None) };
        let machine_id = self.performer(&target, server).await??;
        if self.busy(&server.id) {
            return Err(Error::conflict(BUSY));
        }
        let storage = self.me.upgrade().ok_or_else(|| Error::internal("backups are shutting down"))?;
        let job = self.jobs.open(&server.id, BackupJobKind::Delete).ok_or_else(|| Error::conflict(BUSY))?.id;
        let _hold = self.fleet()?.hold(&machine_id);
        let outcome = self.delete_repository(job, &target, server, &machine_id).await;
        if let Err(error) = outcome {
            log::info(&format!("server {}: backups not deleted: {}", server.id, error.message()));
            self.jobs.finish(job, &Err(error.clone()));
            return Err(error);
        }
        log::info(&format!("server {}: its backups in storage {} are deleted", server.id, target.id));
        Ok(Some(Purged { storage, server_id: server.id.clone(), job }))
    }

    async fn delete_repository(
        &self,
        job: u64,
        target: &StorageTarget,
        server: &BackupServer,
        machine_id: &str,
    ) -> Result<()> {
        let queue = self.queue(&server.id);
        let _turn = queue.lock().await;
        let must_exist = self.usage.of(&target.id, &server.id).await?.is_some_and(|bytes| bytes > 0);
        let password = self.password(&server.id).await?;
        let op = backup_request::Op::DeleteRepository(DeleteRepository { must_exist });
        self.run(job, target, &server.id, machine_id, password, op).await?;
        self.spaces.forget_drive(&target.id);
        self.forget_server(&server.id).await
    }

    async fn target_in_use(&self, server: &BackupServer) -> Result<Option<StorageTarget>> {
        let Some(id) = self.policies.get(&server.id).await?.and_then(|policy| policy.target_id) else {
            return Ok(None);
        };
        Ok(self.targets.get(&id).await?.filter(|target| target.owner_id == server.owner_id))
    }

    async fn performer(
        &self,
        target: &StorageTarget,
        server: &BackupServer,
    ) -> Result<std::result::Result<String, PurgeBlock>> {
        let fleet = self.fleet()?;
        let machines = fleet.owned_by(&server.owner_id).await?.into_iter().map(|state| Candidate {
            online: state.live.is_some(),
            capable: !fleet.lacks(&state.machine.id, Feature::DeleteRepository),
            id: state.machine.id,
        });
        Ok(performer(target.kind, server.machine_id.as_deref(), &machines.collect::<Vec<_>>()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn machine(id: &str, online: bool, capable: bool) -> Candidate {
        Candidate { id: id.into(), online, capable }
    }

    #[test]
    fn a_local_folder_is_deleted_only_on_the_servers_own_machine() {
        let choose = |own, fleet: &[Candidate]| performer(StorageKind::Local, own, fleet);
        let other = || machine("b", true, true);
        assert_eq!(choose(Some("a"), &[other(), machine("a", true, true)]), Ok("a".into()));
        assert_eq!(choose(Some("a"), &[other(), machine("a", false, true)]), Err(PurgeBlock::MachineOffline));
        assert_eq!(choose(Some("a"), &[other(), machine("a", true, false)]), Err(PurgeBlock::AgentOutdated));
        assert_eq!(choose(None, &[other()]), Err(PurgeBlock::NoMachine));
    }

    #[test]
    fn a_cloud_repository_is_deleted_by_any_machine_that_can() {
        let choose = |own, fleet: &[Candidate]| performer(StorageKind::Gdrive, own, fleet);
        let fleet = [machine("b", true, true), machine("a", true, true)];
        assert_eq!(choose(Some("a"), &fleet), Ok("a".into()));
        assert_eq!(choose(None, &fleet), Ok("b".into()));
        assert_eq!(choose(Some("a"), &[machine("a", true, false), machine("b", true, true)]), Ok("b".into()));
        assert_eq!(choose(Some("a"), &[machine("a", true, false)]), Err(PurgeBlock::AgentOutdated));
        assert_eq!(choose(Some("a"), &[machine("a", false, true)]), Err(PurgeBlock::NoneOnline));
    }
}
