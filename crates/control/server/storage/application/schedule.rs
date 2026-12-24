//! Which backup is checked when: each server's about once a week, while the server sleeps on a machine that is on
//! anyway. Nothing is woken, created or kept awake for it. The whole fleet's checks are spread over a day, so that
//! servers that become due together, as after an update, do not all read their storage at once.

use std::collections::HashMap;
use std::time::Duration;

use voltrs::{Result, StatusCode, log};

use super::{BackupServer, StorageService};
use crate::app::now;
use crate::machines::application::MachineService;
use crate::machines::domain::RunPhase;
use crate::servers::application::ServerService;
use crate::storage::domain::{BackupCheck, due};

/// How often due checks are looked for.
pub const CHECKS_EVERY: Duration = Duration::from_secs(5 * 60);
const LOOKS_A_DAY: usize = (24 * 60 * 60 / CHECKS_EVERY.as_secs()) as usize;
/// How long a check that gave way or could not run rests.
pub(super) const RETRY_AFTER: Duration = Duration::from_secs(6 * 3600);

impl StorageService {
    /// Starts the checks whose turn it is, those waiting longest first.
    pub async fn check_due(&self, servers: &ServerService, machines: &MachineService) -> Result<()> {
        let backed_up = self.policies.active().await?;
        let mut last: HashMap<String, BackupCheck> = HashMap::new();
        for check in self.checks.all().await? {
            last.entry(check.server_id.clone()).or_insert(check);
        }
        let mut share = backed_up.len().div_ceil(LOOKS_A_DAY);
        let mut waiting: Vec<_> = backed_up
            .into_iter()
            .map(|policy| (last.get(&policy.server_id), policy.server_id))
            .filter(|(last, server_id)| due(*last, now()) && !self.resting.contains_key(server_id))
            .collect();
        waiting.sort_by_key(|(last, _)| last.map(|check| check.checked_at));
        for (_, server_id) in waiting {
            if share == 0 {
                break;
            }
            match self.check_if_quiet(&server_id, servers, machines).await {
                Ok(true) => share -= 1,
                Ok(false) => {}
                Err(error) => {
                    self.check_later(&server_id);
                    log::info(&format!("server {server_id}: its backup is not checked now: {}", error.message()));
                }
            }
        }
        Ok(())
    }

    /// Starts a check if the server sleeps on a connected machine and its newest snapshot was not checked yet.
    async fn check_if_quiet(
        &self,
        server_id: &str,
        servers: &ServerService,
        machines: &MachineService,
    ) -> Result<bool> {
        let Some(server) = servers.find(server_id).await? else { return Ok(false) };
        let backed_up = BackupServer::of(&server);
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(false) };
        if machines.live().outbound(machine_id).is_none()
            || self.cannot_check(&backed_up)
            || self.checking.held(machine_id)
            || self.busy(server_id)
            || !self.stopped(machine_id, server_id)?
        {
            return Ok(false);
        }
        // Also asleep for those who wait for it: a start may be on its way that the agent has not heard of.
        let run = servers.run(&server, machines).await?;
        if !run.is_some_and(|run| matches!(run.phase, RunPhase::Offline | RunPhase::Failed)) {
            return Ok(false);
        }
        let snapshots = self.snapshots(&backed_up, false).await?.unwrap_or_default();
        let Some(newest) = snapshots.first() else { return Ok(false) };
        if self.checks(server_id).await?.iter().any(|check| check.snapshot_id == newest.id) {
            return Ok(false);
        }
        match self.check(&backed_up, None) {
            Ok(_) => Ok(true),
            Err(error) if error.status() == StatusCode::CONFLICT => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// Leaves the server's backup alone for a while.
    pub(super) fn check_later(&self, server_id: &str) {
        self.resting.insert(server_id.to_owned(), ());
    }
}
