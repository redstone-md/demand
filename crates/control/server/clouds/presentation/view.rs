//! What cloud pages receive: never a secret, and the public half of a key only in part.

use demand_providers::{Arch, Offer, Price, VmState, VmStatus};
use voltrs::prelude::*;

use crate::clouds::domain::{CloudAccount, CloudMachine, CloudProvider, Market};

#[model]
pub struct AccountView {
    pub id: String,
    pub provider: CloudProvider,
    pub name: String,
    pub region: String,
    /// The last characters of the access key id, or the service account's name, to tell keys apart.
    pub key_hint: String,
    pub created_at: i64,
    /// The owner's name when the account is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
}

impl From<CloudAccount> for AccountView {
    fn from(account: CloudAccount) -> Self {
        let key_hint = match account.provider {
            CloudProvider::Aws => {
                let skip = account.key_id.chars().count().saturating_sub(4);
                format!("…{}", account.key_id.chars().skip(skip).collect::<String>())
            }
            // An address, not a key: `demand@my-project`, without the domain all of them share.
            CloudProvider::Gcp => account.key_id.trim_end_matches(".iam.gserviceaccount.com").to_owned(),
        };
        Self {
            id: account.id,
            provider: account.provider,
            name: account.name,
            region: account.region,
            key_hint,
            created_at: account.created_at,
            owner: None,
        }
    }
}

/// The instance's state as the cloud reports it; `unknown` when the cloud could not be asked.
#[model]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum InstanceState {
    Pending,
    Running,
    Stopping,
    Stopped,
    Gone,
    Unknown,
}

impl From<VmState> for InstanceState {
    fn from(state: VmState) -> Self {
        match state {
            VmState::Pending => Self::Pending,
            VmState::Running => Self::Running,
            VmState::Stopping => Self::Stopping,
            VmState::Stopped => Self::Stopped,
            VmState::Gone => Self::Gone,
        }
    }
}

#[model]
pub struct CloudMachineView {
    pub machine_id: String,
    pub name: String,
    pub account_name: String,
    pub provider: CloudProvider,
    pub region: String,
    pub machine_type: String,
    pub disk_gb: u32,
    pub instance_id: String,
    pub market: Market,
    /// When the cloud announced it takes this spot machine back, Unix seconds; `None` since its next start.
    pub interrupted_at: Option<i64>,
    pub state: InstanceState,
    pub public_ip: Option<String>,
    /// Whether the agent has enrolled; until then the machine has no page.
    pub enrolled: bool,
    /// Why the state is unknown.
    pub error: Option<String>,
    pub created_at: i64,
    /// The owner's name when the machine is shared with the viewer; `None` on their own.
    pub owner: Option<String>,
}

impl CloudMachineView {
    pub fn new(
        machine: CloudMachine,
        account: Option<&CloudAccount>,
        status: Result<VmStatus>,
        enrolled: bool,
    ) -> Self {
        let (state, public_ip, error) = match status {
            Ok(status) => (status.state.into(), status.public_ip, None),
            Err(error) => (InstanceState::Unknown, None, Some(error.message().to_owned())),
        };
        Self {
            machine_id: machine.machine_id,
            name: machine.name,
            account_name: account.map(|account| account.name.clone()).unwrap_or_default(),
            provider: account.map_or(CloudProvider::Aws, |account| account.provider),
            region: account.map(|account| account.region.clone()).unwrap_or_default(),
            machine_type: machine.machine_type,
            disk_gb: machine.disk_gb,
            instance_id: machine.instance_id,
            market: machine.market,
            interrupted_at: machine.interrupted_at,
            state,
            public_ip,
            enrolled,
            error,
            created_at: machine.created_at,
            owner: None,
        }
    }
}

/// A machine type in an account's region, with its estimated price in US dollars.
#[model]
pub struct OfferView {
    pub name: String,
    pub cpus: u32,
    pub memory_mb: u32,
    /// `amd64` or `arm64`.
    pub arch: String,
    pub running_per_hour: f64,
    /// As a spot machine, in the region's dearest zone; `None` when its price is not known.
    pub spot_per_hour: Option<f64>,
    pub disk_gb_per_month: f64,
}

impl OfferView {
    pub fn new(offer: &Offer, price: Price, spot_per_hour: Option<f64>) -> Self {
        let arch = match offer.arch {
            Arch::Amd64 => "amd64",
            Arch::Arm64 => "arm64",
        };
        Self {
            name: offer.name.into(),
            cpus: offer.cpus,
            memory_mb: offer.memory_mb,
            arch: arch.into(),
            running_per_hour: price.running_per_hour,
            spot_per_hour,
            disk_gb_per_month: price.disk_gb_per_month,
        }
    }
}
