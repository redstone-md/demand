//! Loaders of the cloud pages.

use voltrs::prelude::*;

use super::plan::SpendingView;
use super::view::{AccountView, CloudMachineView, OfferView};
use crate::access::domain::Capability;
use crate::access::presentation::owners::{OwnerChoice, OwnerNames, owner_choices};
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::clouds::Clouds;
use crate::clouds::application::MAX_DISK_GB;
use crate::clouds::domain::CloudProvider;

/// Why cloud pages are off: the master key could not be loaded.
const DISABLED: &str = "Clouds are off on this instance: its master key cannot be loaded. See the server log.";

#[model]
struct CloudsPage {
    viewer: User,
    accounts: Vec<AccountView>,
    machines: Vec<CloudMachineView>,
    spending: SpendingView,
}

/// A cloud an account can be connected in, with its regions.
#[model]
pub struct CloudChoice {
    pub provider: CloudProvider,
    pub regions: Vec<String>,
}

#[model]
struct AddAccountPage {
    viewer: User,
    /// Accounts the cloud keys can be added to, the viewer's first.
    owners: Vec<OwnerChoice>,
    clouds: Vec<CloudChoice>,
}

#[model]
pub struct DiskLimits {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

/// An account, with the machine types and disk sizes of its cloud and region.
#[model]
pub struct AccountOffers {
    pub account: AccountView,
    pub offers: Vec<OfferView>,
    pub disk: DiskLimits,
    /// The date of the price list, `YYYY-MM-DD`.
    pub priced_on: String,
}

#[model]
struct NewCloudMachinePage {
    viewer: User,
    /// The accounts a machine can be created in, each with what its region offers.
    accounts: Vec<AccountOffers>,
}

/// Enough for Ubuntu, Docker, a Java image and a large world.
const DEFAULT_DISK_GB: u32 = 16;

#[loader("/clouds", guard = signed_in)]
async fn list(ctx: Ctx) -> Result<CloudsPage> {
    let actor = current_actor(&ctx)?;
    let service = ctx.state::<Clouds>().service.clone().ok_or_else(|| Error::internal(DISABLED))?;
    let mut names = OwnerNames::default();
    let mut accounts = Vec::new();
    for account in service.accounts(&actor).await? {
        let owner = names.of(&ctx, &actor, &account.owner_id).await?;
        accounts.push(AccountView { owner, ..AccountView::from(account) });
    }
    let mut machines = Vec::new();
    for (machine, account) in service.machines(&actor).await? {
        let status = match &account {
            Some(account) => service.status(&machine, account).await,
            None => Err(Error::not_found()),
        };
        let enrolled = service.enrolled(&machine.machine_id).await?;
        let owner = names.of(&ctx, &actor, &machine.owner_id).await?;
        machines.push(CloudMachineView { owner, ..CloudMachineView::new(machine, account.as_ref(), status, enrolled) });
    }
    // Spending is the viewer's own: budgets of shared accounts belong to their owners' totals.
    let spending = service.spending(actor.id()).await?.into();
    Ok(CloudsPage { viewer: actor.user, accounts, machines, spending })
}

/// Every cloud Demand can connect.
pub fn cloud_choices() -> Vec<CloudChoice> {
    let regions = |provider: CloudProvider| provider.catalog().regions.iter().map(|region| (*region).into()).collect();
    CloudProvider::ALL.into_iter().map(|provider| CloudChoice { provider, regions: regions(provider) }).collect()
}

#[loader("/clouds/new", guard = signed_in)]
async fn add(ctx: Ctx) -> Result<AddAccountPage> {
    let actor = current_actor(&ctx)?;
    let owners = owner_choices(&ctx, &actor, Capability::CloudsManage).await?;
    Ok(AddAccountPage { viewer: actor.user, owners, clouds: cloud_choices() })
}

#[loader("/machines/new/cloud", guard = signed_in)]
async fn new_machine(ctx: Ctx) -> Result<NewCloudMachinePage> {
    let actor = current_actor(&ctx)?;
    let service = ctx.state::<Clouds>().service.clone().ok_or_else(|| Error::internal(DISABLED))?;
    let mut names = OwnerNames::default();
    let mut accounts = Vec::new();
    for account in service.accounts(&actor).await? {
        let owner = names.of(&ctx, &actor, &account.owner_id).await?;
        let catalog = account.provider.catalog();
        let mut offers = Vec::new();
        for (offer, price) in catalog.priced(&account.region) {
            offers.push(OfferView::new(offer, price, service.spot_price(&account, offer.name, "").await));
        }
        accounts.push(AccountOffers {
            account: AccountView { owner, ..AccountView::from(account) },
            offers,
            disk: DiskLimits { min: catalog.min_disk_gb, max: MAX_DISK_GB, default: DEFAULT_DISK_GB },
            priced_on: catalog.priced_on.into(),
        });
    }
    Ok(NewCloudMachinePage { viewer: actor.user, accounts })
}
