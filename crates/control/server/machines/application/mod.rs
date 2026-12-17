//! Use cases of machines: enrolment tokens, enrolment, the list an owner sees, removal, and the
//! sessions the gateway reports.

mod authority;
mod history;
mod live;

use std::sync::Arc;

use demand_protocol::JoinToken;
use demand_protocol::v1::{ControlMessage, ServerPhase, ServerStatus};
use tokio::sync::OnceCell;
use voltrs::{Error, Result};

pub use authority::{Authority, sha256_hex};
pub use history::{History, HistoryRange};
pub use live::{Attached, Heartbeat, Live, LiveStatus, Outbound};

use crate::app::now;
use crate::auth::application::secrets::digest;
use crate::auth::domain::{Role, User};
use crate::machines::domain::{
    AuthorityRepository, EnrolmentToken, Machine, MachineFacts, MachineRepository, RunPhase, SampleRepository,
    ServerRun, TokenRepository,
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
    history: History,
    gateway_url: String,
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
        Self { machines, tokens, authorities, authority: OnceCell::new(), live: Live::default(), history, gateway_url }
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

    /// A one-time token that enrols a machine named `name` for `owner`, with the command that uses it.
    pub async fn issue(&self, owner: &User, name: &str) -> Result<IssuedToken> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(Error::validation([("name", format!("Use 1 to {MAX_NAME} characters."))]));
        }
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let created_at = now();
        let token = EnrolmentToken {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            name: name.to_owned(),
            secret_sha256: digest(&secret),
            created_at,
            expires_at: created_at + TOKEN_TTL_SECONDS,
        };
        self.tokens.insert(&token).await?;
        let join = JoinToken { secret, authority_sha256: self.authority().await?.sha256().to_owned() };
        Ok(IssuedToken { token, command: format!("demand-agent join {} {join}", self.gateway_url) })
    }

    pub async fn pending(&self, owner: &User) -> Result<Vec<EnrolmentToken>> {
        self.tokens.pending(&owner.id, now()).await
    }

    pub async fn revoke_token(&self, viewer: &User, id: &str) -> Result<()> {
        match self.tokens.get(id).await? {
            Some(token) if owns(viewer, &token.owner_id) => self.tokens.delete(id).await,
            _ => Err(Error::not_found()),
        }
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

    /// Deletes the machine and closes its connection; its certificate stops working at once.
    pub async fn remove(&self, viewer: &User, id: &str) -> Result<Machine> {
        let machine = self.visible(viewer, id).await?.machine;
        self.machines.delete(&machine.id).await?;
        self.live.kick(&machine.id);
        self.history.forget(&machine.id).await?;
        Ok(machine)
    }

    /// Spends the token with this secret and certifies the key in `csr_pem` as a new machine.
    pub async fn enrol(&self, secret: &str, csr_pem: &str) -> Result<(Machine, String)> {
        // Signing first means a malformed request does not spend the token.
        let id = uuid::Uuid::now_v7().to_string();
        let (certificate_pem, certificate_sha256) = self.authority().await?.sign_machine(csr_pem, &id)?;
        let token = self
            .tokens
            .take(&digest(&secret.to_ascii_lowercase()), now())
            .await?
            .ok_or_else(|| Error::unauthorized("the token is unknown, used or expired"))?;
        let machine = Machine {
            id,
            owner_id: token.owner_id.clone(),
            name: token.name.clone(),
            certificate_sha256,
            facts: MachineFacts::default(),
            enrolled_at: now(),
            last_seen_at: None,
        };
        if let Err(error) = self.machines.insert(&machine).await {
            // The token was spent for a machine that was never stored: give it back so the command still works.
            let _ = self.tokens.insert(&token).await;
            return Err(error);
        }
        Ok((machine, certificate_pem))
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
            ServerPhase::Removed => return self.live.server(id, serial, &status.id, None),
            ServerPhase::Offline | ServerPhase::Unspecified => RunPhase::Offline,
        };
        let detail = status.detail.chars().take(MAX_DETAIL).collect();
        self.live.server(id, serial, &status.id, Some(ServerRun { phase, detail }));
    }

    /// The machine as stored, whoever owns it.
    pub async fn get(&self, id: &str) -> Result<Option<Machine>> {
        self.machines.get(id).await
    }

    /// Sends a command to the machine's agent.
    pub async fn send(&self, id: &str, message: ControlMessage) -> Result<()> {
        let outbound = self.live.outbound(id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        outbound.send(Ok(message)).await.map_err(|_| Error::bad_request(OFFLINE))
    }

    /// Ends session `serial`, unless a newer one replaced it.
    pub async fn disconnected(&self, id: &str, serial: u64) -> Result<()> {
        if self.live.detach(id, serial) {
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
