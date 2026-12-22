//! Telling agents which servers live on their machine. An agent that comes back after its servers went on
//! elsewhere learns it here, stops them and puts their data away.

use std::time::Instant;

use demand_protocol::v1::{HomePlace, ServerHome, ServerHomes, SetAside};
use voltrs::{Result, log};

use super::resume::GONE_AFTER;
use super::{MoveService, lock};
use crate::bridges::Bridges;
use crate::machines::application::{AgentObserver, Hold, StopObserver};
use crate::machines::domain::RunPhase;
use crate::moves::domain::{CopyKind, ServerCopy};

impl MoveService {
    /// Sends machine `machine_id` where the servers it holds data of live.
    pub(super) async fn tell(&self, machine_id: &str) -> Result<()> {
        if !self.machines()?.copies(machine_id) {
            return Ok(());
        }
        let homes = self.homes_on(machine_id).await?;
        self.machines()?.tell_homes(machine_id, ServerHomes { homes }).await;
        Ok(())
    }

    async fn homes_on(&self, machine_id: &str) -> Result<Vec<ServerHome>> {
        let mut homes = Vec::new();
        let home = |server_id: &str, epoch: u64, place: HomePlace| ServerHome {
            server_id: server_id.to_owned(),
            epoch,
            place: place.into(),
        };
        for record in self.homes.leaving(machine_id).await? {
            let server = self.servers()?.find(&record.server_id).await?;
            if server.is_some_and(|server| server.restore_pending) {
                homes.push(home(&record.server_id, record.epoch, HomePlace::Here));
            }
        }
        for server in self.servers()?.placed_on(machine_id).await? {
            let record = self.homes.get(&server.id).await?;
            // On its way here: nothing to say until its data arrived.
            if record.origin.is_none() || !server.restore_pending {
                homes.push(home(&server.id, record.epoch, HomePlace::Here));
            }
        }
        for copy in self.homes.copies_on(machine_id).await? {
            if homes.iter().any(|home| home.server_id == copy.server_id) {
                continue;
            }
            let place = match copy.kind {
                CopyKind::Aside => HomePlace::Aside,
                // Still needed as it is should the start at the new home fail.
                CopyKind::Leaving if self.servers()?.waking(&copy.server_id) => continue,
                CopyKind::Leaving | CopyKind::Spare => HomePlace::Spare,
            };
            let epoch = self.homes.get(&copy.server_id).await?.epoch;
            homes.push(home(&copy.server_id, epoch, place));
        }
        Ok(homes)
    }

    /// Data that lost its home came back. With nothing newer in it than what the server went on from, it is
    /// deleted; otherwise the owner is asked.
    async fn aside_reported(&self, machine_id: &str, aside: &SetAside) -> Result<()> {
        let Some(server) = self.servers()?.find(&aside.server_id).await? else { return Ok(()) };
        let owner = self.machines()?.get(machine_id).await?.map(|machine| machine.owner_id);
        if owner.as_deref() != Some(server.owner_id.as_str()) {
            return Ok(());
        }
        let modified_at = aside.modified_at.saturating_mul(1000);
        let copy = ServerCopy {
            server_id: server.id.clone(),
            machine_id: machine_id.to_owned(),
            kind: CopyKind::Aside,
            taken_at: modified_at,
            bytes: aside.bytes,
            at_rest: false,
        };
        self.homes.keep(&copy).await?;
        if modified_at <= self.homes.get(&server.id).await?.resumed_at {
            return self.discard(&copy).await;
        }
        Ok(())
    }

    fn in_background(
        &self,
        machine_id: &str,
        what: &'static str,
        work: impl Future<Output = Result<()>> + Send + 'static,
    ) {
        let machine_id = machine_id.to_owned();
        tokio::spawn(async move {
            if let Err(error) = work.await {
                log::error(&format!("machine {machine_id}: {what}: {}", error.message()));
            }
        });
    }
}

impl AgentObserver for MoveService {
    fn session_ready(&self, machine_id: &str) {
        let Ok(me) = self.me() else { return };
        let id = machine_id.to_owned();
        self.in_background(machine_id, "not told where its servers live", async move { me.tell(&id).await });
    }

    fn session_ended(&self, machine_id: &str) {
        lock(&self.left_at).insert(machine_id.to_owned(), Instant::now());
        let Ok(me) = self.me() else { return };
        let id = machine_id.to_owned();
        self.in_background(machine_id, "bridges not told that it is gone", async move {
            tokio::time::sleep(GONE_AFTER).await;
            if me.machines()?.live().outbound(&id).is_none() {
                for server in me.servers()?.placed_on(&id).await? {
                    me.app()?.state::<Bridges>().service.server_changed(&server.id, None).await?;
                }
            }
            Ok(())
        });
    }

    fn set_aside(&self, machine_id: &str, aside: &SetAside) {
        let Ok(me) = self.me() else { return };
        let (id, aside) = (machine_id.to_owned(), aside.clone());
        let work = async move { me.aside_reported(&id, &aside).await };
        self.in_background(machine_id, "data set aside is not noted", work);
    }
}

impl StopObserver for MoveService {
    fn may_change(&self, server_id: &str) -> Result<()> {
        self.not_carrying(server_id)
    }

    fn touched(&self, server_id: &str) {
        self.changed(server_id);
    }

    fn stopped(&self, machine_id: &str, server_id: &str, before: RunPhase, _after: RunPhase, hold: Hold) {
        self.changed(server_id);
        // A failed install has nothing worth keeping.
        if matches!(before, RunPhase::Starting | RunPhase::Online | RunPhase::Stopping) {
            self.spare_after_stop(machine_id, server_id, hold);
        }
    }
}
