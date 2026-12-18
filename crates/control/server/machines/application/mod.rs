//! Use cases of machines: enrolment tokens, enrolment, the list an owner sees, removal, and the
//! sessions the gateway reports.

mod authority;
mod backups;
mod console;
mod enrolment;
mod history;
mod live;
mod observer;
mod placement;
mod reports;
mod requests;
mod stops;

use std::sync::{Arc, OnceLock, Weak};

use demand_protocol::v1::{ControlMessage, control_message};
use tokio::sync::OnceCell;
use voltrs::{Error, Result};

pub use authority::{Authority, sha256_hex};
use backups::BackupStreams;
pub use console::ConsoleSlice;
pub use history::{History, HistoryRange};
pub use live::{Attached, Heartbeat, Live, LiveStatus, OnlineServer, Outbound};
pub use observer::AgentObserver;
use requests::Requests;
pub use stops::{Hold, StopObserver};

use crate::access::domain::{Actor, Capability};
use crate::app::now;
use crate::machines::domain::{
    AuthorityRepository, EnrolmentToken, Machine, MachineFacts, MachineRepository, Provisioner, SampleRepository,
    TokenRepository, Waker,
};

/// How long an enrolment token works.
pub const TOKEN_TTL_SECONDS: i64 = 60 * 60;
/// How often agents report; the gateway drops a connection after three missed heartbeats.
pub const HEARTBEAT_SECONDS: u32 = 30;
/// Why the gateway turns away a machine that no longer exists.
pub const REMOVED: &str = "this machine was removed from Demand; enrol it again";
/// Why a command cannot reach a machine.
pub const OFFLINE: &str = "The machine is offline: start its agent and try again.";
const MAX_NAME: usize = 60;

/// A token just issued: the text is shown once and never stored.
pub struct IssuedToken {
    pub token: EnrolmentToken,
    /// The arguments of `demand-agent join`: the gateway URL and the token.
    pub join: String,
    pub command: String,
}

/// A machine with its connection, if it has one.
pub struct MachineState {
    pub machine: Machine,
    pub live: Option<LiveStatus>,
}

pub struct MachineService {
    machines: Arc<dyn MachineRepository>,
    tokens: Arc<dyn TokenRepository>,
    authorities: Arc<dyn AuthorityRepository>,
    /// Loaded, or created, on first use: the module is registered before the server runs anything async.
    authority: OnceCell<Authority>,
    live: Live,
    requests: Requests,
    backups: BackupStreams,
    history: History,
    gateway_url: String,
    /// Set once by the clouds module; without it every machine is one Demand cannot power.
    waker: OnceLock<Arc<dyn Waker>>,
    provisioner: OnceLock<Arc<dyn Provisioner>>,
    stop_observer: OnceLock<Arc<dyn StopObserver>>,
    agent_observer: OnceLock<Arc<dyn AgentObserver>>,
    /// Machines kept awake, with how many holds each; see `hold`.
    holds: std::sync::Mutex<std::collections::HashMap<String, usize>>,
    /// This service itself, for holds that release it when dropped.
    me: Weak<MachineService>,
}

impl MachineService {
    pub fn new(
        machines: Arc<dyn MachineRepository>,
        tokens: Arc<dyn TokenRepository>,
        authorities: Arc<dyn AuthorityRepository>,
        samples: Arc<dyn SampleRepository>,
        gateway_url: String,
    ) -> Arc<Self> {
        let history = History::new(samples);
        Arc::new_cyclic(|me| Self {
            machines,
            tokens,
            authorities,
            authority: OnceCell::new(),
            live: Live::default(),
            requests: Requests::default(),
            history,
            gateway_url,
            waker: OnceLock::new(),
            provisioner: OnceLock::new(),
            stop_observer: OnceLock::new(),
            agent_observer: OnceLock::new(),
            holds: Default::default(),
            backups: BackupStreams::default(),
            me: me.clone(),
        })
    }

    /// Lets machines be started and stopped by whoever backs them, such as a cloud account.
    pub fn set_waker(&self, waker: Arc<dyn Waker>) {
        let _ = self.waker.set(waker);
    }

    /// Lets servers placed automatically get a machine created for them.
    pub fn set_provisioner(&self, provisioner: Arc<dyn Provisioner>) {
        let _ = self.provisioner.set(provisioner);
    }

    /// Whether the owner has a cloud to create machines in.
    pub async fn can_provision(&self, owner_id: &str) -> Result<bool> {
        match self.provisioner.get() {
            Some(provisioner) => provisioner.can_provision(owner_id).await,
            None => Ok(false),
        }
    }

    /// Creates a machine for a server of `memory_mb`, in the cheapest place that fits it.
    pub async fn provision(&self, owner_id: &str, name: &str, memory_mb: u32) -> Result<String> {
        let provisioner = self.provisioner.get().ok_or_else(|| Error::bad_request(NO_CLOUD))?;
        provisioner.provision(owner_id, name, memory_mb).await
    }

    /// Deletes a machine created for a server. Without clouds it fails, so the server is kept and its
    /// paid machine is not forgotten.
    pub async fn release(&self, id: &str) -> Result<()> {
        self.not_held(id)?;
        let provisioner = self.provisioner.get().ok_or_else(|| Error::internal("cloud machines are unavailable"))?;
        provisioner.release(id).await
    }

    /// Whether Demand can start this offline machine.
    pub async fn can_wake(&self, id: &str) -> Result<bool> {
        match self.waker.get() {
            Some(waker) => waker.can_wake(id).await,
            None => Ok(false),
        }
    }

    pub async fn authority(&self) -> Result<&Authority> {
        self.authority.get_or_try_init(|| Authority::load_or_create(self.authorities.as_ref())).await
    }

    pub fn live(&self) -> &Live {
        &self.live
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    /// The actor's machines, then those of owners who let them manage machines, each owner's by name.
    pub async fn list(&self, actor: &Actor) -> Result<Vec<MachineState>> {
        let mut machines = self.owned_by(actor.id()).await?;
        for grant in actor.reach(Capability::MachinesManage) {
            machines.extend(self.owned_by(&grant.grantor_id).await?);
        }
        Ok(machines)
    }

    /// The machines of user `owner_id`, by name.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<MachineState>> {
        let machines = self.machines.list(owner_id).await?;
        Ok(machines.into_iter().map(|machine| self.state(machine)).collect())
    }

    /// The machine if the actor may manage it.
    pub async fn authorize(&self, actor: &Actor, id: &str) -> Result<MachineState> {
        let machine = self.machines.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&machine.owner_id, Capability::MachinesManage, None)?;
        Ok(self.state(machine))
    }

    /// Deletes the machine and closes its connection; its certificate stops working at once. What backs
    /// it, such as a cloud instance, is deleted first, so a failure there leaves the machine to retry.
    pub async fn remove(&self, actor: &Actor, id: &str) -> Result<Machine> {
        let machine = self.authorize(actor, id).await?.machine;
        self.discard(machine).await
    }

    /// Deletes a machine already checked by the caller.
    pub async fn discard(&self, machine: Machine) -> Result<Machine> {
        self.not_held(&machine.id)?;
        if let Some(waker) = self.waker.get() {
            waker.removed(&machine.id).await?;
        }
        self.machines.delete(&machine.id).await?;
        self.live.kick(&machine.id);
        self.history.forget(&machine.id).await?;
        Ok(machine)
    }

    /// The machine a client certificate belongs to.
    pub async fn by_certificate(&self, certificate_der: &[u8]) -> Result<Option<Machine>> {
        self.machines.by_certificate(&sha256_hex(certificate_der)).await
    }

    /// Records a new session: what the agent reported, and that the machine is online.
    pub async fn connected(
        &self,
        id: &str,
        facts: &MachineFacts,
        address: Option<std::net::IpAddr>,
        outbound: Outbound,
    ) -> Result<Attached> {
        let at = now();
        self.machines.seen(id, Some(facts), at).await?;
        let attached = self.live.attach(id, at, facts, address, outbound);
        // `remove` deletes the row before it kicks, so a row seen after attaching means a later
        // removal will find this session; a missing one means the removal already ran.
        if self.machines.get(id).await?.is_none() {
            self.live.detach(id, attached.serial);
            return Err(Error::forbidden(REMOVED));
        }
        Ok(attached)
    }

    /// Stores a heartbeat of session `serial` and adds it to the history.
    pub async fn reported(&self, id: &str, serial: u64, heartbeat: Heartbeat) -> Result<()> {
        match self.live.report(id, serial, heartbeat) {
            Some(sample) => self.history.record(id, now(), sample).await,
            None => Ok(()),
        }
    }

    /// The machine as stored, whoever owns it.
    pub async fn get(&self, id: &str) -> Result<Option<Machine>> {
        self.machines.get(id).await
    }

    /// Sends a command to the machine's agent. A start for an offline machine that Demand can power
    /// wakes it and waits for its agent; a stop then cancels that start.
    pub async fn send(&self, id: &str, message: ControlMessage) -> Result<()> {
        if let Some(outbound) = self.live.outbound(id) {
            return outbound.send(Ok(message)).await.map_err(|_| Error::bad_request(OFFLINE));
        }
        match &message.body {
            Some(control_message::Body::StopServer(_)) => {}
            Some(control_message::Body::StartServer(_)) => match self.waker.get() {
                Some(waker) if waker.wake(id).await? => {}
                _ => return Err(Error::bad_request(OFFLINE)),
            },
            _ => return Err(Error::bad_request(OFFLINE)),
        }
        self.live.enqueue(id, message);
        // The agent may have attached while the machine was woken, after its queue was delivered.
        self.deliver_queued(id).await;
        Ok(())
    }

    /// Hands a newly connected agent the commands kept while its machine was waking.
    pub async fn deliver_queued(&self, id: &str) {
        let Some(outbound) = self.live.outbound(id) else { return };
        let mut queued = self.live.take_queued(id).into_iter();
        while let Some(message) = queued.next() {
            if let Err(failed) = outbound.send(Ok(message)).await {
                // The agent went away: keep the rest for its next connection.
                for message in failed.0.into_iter().chain(queued) {
                    self.live.enqueue(id, message);
                }
                return;
            }
        }
    }

    /// Ends session `serial`, unless a newer one replaced it.
    pub async fn disconnected(&self, id: &str, serial: u64) -> Result<()> {
        if self.live.detach(id, serial) {
            self.requests.abandon(id);
            self.backups.abandon(id);
            self.machines.seen(id, None, now()).await?;
            self.history.flush(id).await?;
            if let Some(observer) = self.agent_observer.get() {
                observer.session_ended(id);
            }
        }
        Ok(())
    }

    fn state(&self, machine: Machine) -> MachineState {
        let live = self.live.status(&machine.id);
        MachineState { machine, live }
    }
}

const NO_CLOUD: &str = "Connect a cloud account to place servers automatically.";
