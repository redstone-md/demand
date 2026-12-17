//! Loaders of the cloud pages.

use demand_providers::aws::{OFFERS, REGIONS};
use voltrs::prelude::*;

use super::plan::SpendingView;
use super::view::{AccountView, CloudMachineView, OfferView};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::clouds::Clouds;
use crate::clouds::application::DISK_GB;

/// Why cloud pages are off: the master key could not be loaded.
const DISABLED: &str = "Clouds are off on this instance: its master key cannot be loaded. See the server log.";

#[model]
struct CloudsPage {
    viewer: User,
    accounts: Vec<AccountView>,
    machines: Vec<CloudMachineView>,
    spending: SpendingView,
}

#[model]
struct AddAccountPage {
    viewer: User,
    regions: Vec<String>,
}

#[model]
pub struct DiskLimits {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

#[model]
struct NewCloudMachinePage {
    viewer: User,
    accounts: Vec<AccountView>,
    offers: Vec<OfferView>,
    disk: DiskLimits,
}

/// Enough for Ubuntu, Docker, a Java image and a large world.
const DEFAULT_DISK_GB: u32 = 16;

#[loader("/clouds", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<CloudsPage> {
    let viewer = current_user(&ctx)?;
    let service = ctx.state::<Clouds>().service.clone().ok_or_else(|| Error::internal(DISABLED))?;
    let accounts = service.accounts(&viewer).await?;
    let mut machines = Vec::new();
    for (machine, account) in service.machines(&viewer).await? {
        let status = match &account {
            Some(account) => service.status(&machine, account).await,
            None => Err(Error::not_found()),
        };
        let enrolled = service.enrolled(&machine.machine_id).await?;
        machines.push(CloudMachineView::new(machine, account.as_ref(), status, enrolled));
    }
    let spending = service.spending(&viewer.id).await?.into();
    Ok(CloudsPage { viewer, accounts: accounts.into_iter().map(AccountView::from).collect(), machines, spending })
}

#[loader("/clouds/new", guard = signed_in)]
async fn add(ctx: Ctx) -> Result<AddAccountPage> {
    Ok(AddAccountPage { viewer: current_user(&ctx)?, regions: REGIONS.iter().map(|region| (*region).into()).collect() })
}

#[loader("/machines/new/cloud", guard = signed_in)]
async fn new_machine(ctx: Ctx) -> Result<NewCloudMachinePage> {
    let viewer = current_user(&ctx)?;
    let service = ctx.state::<Clouds>().service.clone().ok_or_else(|| Error::internal(DISABLED))?;
    let accounts = service.accounts(&viewer).await?.into_iter().map(AccountView::from).collect();
    Ok(NewCloudMachinePage {
        viewer,
        accounts,
        offers: OFFERS.iter().map(OfferView::from).collect(),
        disk: DiskLimits { min: *DISK_GB.start(), max: *DISK_GB.end(), default: DEFAULT_DISK_GB },
    })
}
