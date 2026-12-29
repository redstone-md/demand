//! Prices and spending as pages show them: where automatic placement would put a server (an own machine
//! for free, else a cloud quote) and the owner's credits.

use voltrs::prelude::*;

use crate::clouds::Clouds;
use crate::clouds::application::{OVERHEAD_MB, Quote, Spending};
use crate::clouds::domain::CloudProvider;
use crate::machines::Machines;
use crate::servers::Servers;

/// One of the owner's own machines offered to automatic placement; it costs nothing.
#[model]
pub struct OwnMachineView {
    pub machine_id: String,
    pub name: String,
    pub total_mb: u32,
    /// What is left for a new server after the system and the servers already placed there.
    pub free_mb: u32,
    /// What is left beside the servers that run there now.
    pub free_now_mb: u32,
}

/// A machine type in one of the owner's accounts, with its estimated price in US dollars.
#[model]
pub struct QuoteView {
    pub account_name: String,
    pub provider: CloudProvider,
    pub region: String,
    pub machine_type: String,
    pub cpus: u32,
    pub memory_mb: u32,
    pub running_per_hour: f64,
    /// As a spot machine; `None` when its price is not known.
    pub spot_per_hour: Option<f64>,
    pub disk_per_month: f64,
    /// Credits left on this quote's account, when entered.
    pub credits_left: Option<f64>,
}

impl QuoteView {
    fn new(quote: Quote, disk_gb: u32, credits_left: Option<f64>) -> Self {
        Self {
            account_name: quote.account_name,
            provider: quote.provider,
            region: quote.region,
            machine_type: quote.machine_type.into(),
            cpus: quote.cpus,
            memory_mb: quote.memory_mb,
            running_per_hour: quote.running_per_hour,
            spot_per_hour: quote.spot_per_hour,
            disk_per_month: quote.disk_gb_per_month * f64::from(disk_gb),
            credits_left,
        }
    }
}

/// What the server forms need to show the machine automatic placement picks and what it costs.
#[model]
pub struct CloudPlan {
    /// Picked first, the least loaded that fits; empty when none is offered and online.
    pub own: Vec<OwnMachineView>,
    /// Cheapest first, without accounts whose entered credits are used up.
    pub quotes: Vec<QuoteView>,
    /// Memory a machine needs beside the server's.
    pub overhead_mb: u32,
}

/// The owner's automatic placement options for a server that needs a disk of `disk_gb`, or `None` with neither an own machine offered nor a cloud.
pub async fn plan(ctx: &Ctx, owner_id: &str, disk_gb: u32) -> Result<Option<CloudPlan>> {
    let fleet = &ctx.state::<Machines>().service;
    let own: Vec<OwnMachineView> = ctx
        .state::<Servers>()
        .service
        .own_capacity(owner_id, None, fleet)
        .await?
        .into_iter()
        .map(|machine| OwnMachineView {
            free_mb: machine.free_mb(),
            free_now_mb: machine.free_now_mb(),
            machine_id: machine.machine_id,
            name: machine.name,
            total_mb: machine.total_mb,
        })
        .collect();
    let service = ctx.state::<Clouds>().service.clone();
    // Used-up credits make `affordable` refuse; the form then shows no quote rather than an error.
    let quotes = match &service {
        Some(service) => service.affordable(owner_id).await.unwrap_or_default(),
        None => Vec::new(),
    };
    if quotes.is_empty() && own.is_empty() {
        return Ok(None);
    }
    let spending = match &service {
        Some(service) => Some(service.spending(owner_id).await?),
        None => None,
    };
    let left = |account_id: &str| spending.as_ref()?.accounts.iter().find(|spend| spend.account_id == account_id)?.left;
    Ok(Some(CloudPlan {
        own,
        quotes: quotes
            .into_iter()
            .map(|quote| {
                let credits_left = left(&quote.account_id);
                QuoteView::new(quote, disk_gb, credits_left)
            })
            .collect(),
        overhead_mb: OVERHEAD_MB,
    }))
}

/// Credits and spending of one account.
#[model]
pub struct AccountSpendView {
    pub account_id: String,
    pub credits: Option<f64>,
    pub spent: f64,
    pub left: Option<f64>,
    /// Unix seconds.
    pub expires_at: Option<i64>,
}

/// The owner's estimated spending across accounts.
#[model]
pub struct SpendingView {
    pub accounts: Vec<AccountSpendView>,
    pub last_week: f64,
    pub last_month: f64,
    pub per_day: f64,
    pub running_per_hour: f64,
    pub sleeping_per_hour: f64,
    pub left: Option<f64>,
}

impl From<Spending> for SpendingView {
    fn from(spending: Spending) -> Self {
        Self {
            accounts: spending
                .accounts
                .into_iter()
                .map(|account| AccountSpendView {
                    account_id: account.account_id,
                    credits: account.credits,
                    spent: account.spent,
                    left: account.left,
                    expires_at: account.expires_at,
                })
                .collect(),
            last_week: spending.last_week,
            last_month: spending.last_month,
            per_day: spending.per_day,
            running_per_hour: spending.running_per_hour,
            sleeping_per_hour: spending.sleeping_per_hour,
            left: spending.left,
        }
    }
}
