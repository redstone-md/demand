//! Use cases of machines: enrolment tokens, enrolment, the list an owner sees, removal, and the
//! sessions the gateway reports.

mod authority;
mod console;
mod enrolment;
mod history;
mod live;
mod requests;

use std::sync::{Arc, OnceLock};

use demand_protocol::v1::{ConsoleOutput, ControlMessage, ServerPhase, ServerStatus, control_message};
use tokio::sync::OnceCell;
use voltrs::{Error, Result, log};

pub use authority::{Authority, sha256_hex};
pub use console::ConsoleSlice;
pub use history::{History, HistoryRange};
pub use live::{Attached, Heartbeat, Live, LiveStatus, Outbound};
use requests::Requests;

use crate::app::now;
use crate::auth::domain::{Role, User};
use crate::machines::domain::{
    AuthorityRepository, EnrolmentToken, Machine, MachineFacts, MachineRepository, Provisioner, RunPhase,
    SampleRepository, ServerRun, TokenRepository, Waker,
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
/// Agents send a console line at most; more is cut.
const MAX_DETAIL: usize = 300;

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
    history: History,
    gateway_url: String,
    /// Set once by the clouds module; without it every machine is one Demand cannot power.
    waker: OnceLock<Arc<dyn Waker>>,
    provisioner: OnceLock<Arc<dyn Provisioner>>,
}

impl MachineService {
    pub fn new(
        machines: Arc<dyn MachineRepository>,
        tokens: Arc<dyn TokenRepository>,
        authorities: Arc<dyn AuthorityRepository>,
        samples: Arc<dyn SampleRepository>,
        gateway_url: String,
    ) -> Self {
        let history = History::new(samples);
        Self {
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
        }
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
    pub async fn provision(&self, owner: &User, name: &str, memory_mb: u32) -> Result<String> {
        let provisioner = self.provisioner.get().ok_or_else(|| Error::bad_request(NO_CLOUD))?;
        provisioner.provision(owner, name, memory_mb).await
    }

    /// Deletes a machine created for a server. Without clouds it fails, so the server is kept and its
    /// paid machine is not forgotten.
    pub async fn release(&self, owner: &User, id: &str) -> Result<()> {
        let provisioner = self.provisioner.get().ok_or_else(|| Error::internal("cloud machines are unavailable"))?;
        provisioner.release(owner, id).await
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

    /// The owner's machines, by name.
    pub async fn list(&self, owner: &User) -> Result<Vec<MachineState>> {
        self.owned_by(&owner.id).await
    }

    /// The machines of user `owner_id`, by name.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<MachineState>> {
        let machines = self.machines.list(owner_id).await?;
        Ok(machines.into_iter().map(|machine| self.state(machine)).collect())
    }

    pub async fn visible(&self, viewer: &User, id: &str) -> Result<MachineState> {
        match self.machines.get(id).await? {
            Some(machine) if owns(viewer, &machine.owner_id) => Ok(self.state(machine)),
            _ => Err(Error::not_found()),
        }
    }

    /// Deletes the machine and closes its connection; its certificate stops working at once. What backs
    /// it, such as a cloud instance, is deleted first, so a failure there leaves the machine to retry.
    pub async fn remove(&self, viewer: &User, id: &str) -> Result<Machine> {
        let machine = self.visible(viewer, id).await?.machine;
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
    pub async fn connected(&self, id: &str, facts: &MachineFacts, outbound: Outbound) -> Result<Attached> {
        let at = now();
        self.machines.seen(id, Some(facts), at).await?;
        let attached = self.live.attach(id, at, facts, outbound);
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

    /// Stores a server status the agent of session `serial` sent.
    pub fn server_reported(&self, id: &str, serial: u64, status: ServerStatus) {
        let phase = match status.phase() {
            ServerPhase::Installing => RunPhase::Installing,
            ServerPhase::Starting => RunPhase::Starting,
            ServerPhase::Online => RunPhase::Online,
            ServerPhase::Stopping => RunPhase::Stopping,
            ServerPhase::Failed => RunPhase::Failed,
            ServerPhase::Removed => {
                self.live.server(id, serial, &status.id, None);
                return;
            }
            ServerPhase::Offline | ServerPhase::Unspecified => RunPhase::Offline,
        };
        let detail = status.detail.chars().take(MAX_DETAIL).collect();
        let before = self.live.server(id, serial, &status.id, Some(ServerRun { phase, detail }));
        // A machine that sleeps between sessions goes back to sleep when its last server stops.
        let stopped = matches!(phase, RunPhase::Offline | RunPhase::Failed)
            && before.is_some_and(|run| !matches!(run.phase, RunPhase::Offline | RunPhase::Failed));
        if let Some(waker) = self.waker.get().filter(|_| stopped && !self.live.busy(id)) {
            let (waker, id) = (waker.clone(), id.to_owned());
            tokio::spawn(async move {
                if let Err(error) = waker.sleep(&id).await {
                    log::error(&format!("machine {id} cannot sleep: {}", error.message()));
                }
            });
        }
    }

    /// Keeps console lines the agent of session `serial` sent.
    pub fn console_reported(&self, id: &str, serial: u64, output: ConsoleOutput) {
        self.live.console_output(id, serial, &output.id, output.lines);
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
            self.machines.seen(id, None, now()).await?;
            self.history.flush(id).await?;
        }
        Ok(())
    }

    fn state(&self, machine: Machine) -> MachineState {
        let live = self.live.status(&machine.id);
        MachineState { machine, live }
    }
}

fn owns(viewer: &User, owner_id: &str) -> bool {
    viewer.id == owner_id || viewer.role == Role::Admin
}

const NO_CLOUD: &str = "Connect a cloud account to place servers automatically.";
