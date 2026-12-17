//! Prices and spending as pages show them: the quotes of automatic placement and the owner's credits.

use voltrs::prelude::*;

use crate::clouds::Clouds;
use crate::clouds::application::{OVERHEAD_MB, Quote, Spending};
use crate::clouds::domain::CloudProvider;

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
    pub disk_per_month: f64,
    /// Credits left on this quote's account, when entered.
    pub credits_left: Option<f64>,
}

impl QuoteView {
    fn new(quote: Quote, credits_left: Option<f64>) -> Self {
        Self {
            account_name: quote.account_name,
            provider: quote.provider,
            region: quote.region,
            machine_type: quote.machine_type.into(),
            cpus: quote.cpus,
            memory_mb: quote.memory_mb,
            running_per_hour: quote.running_per_hour,
            disk_per_month: quote.disk_per_month,
            credits_left,
        }
    }
}

/// What the server forms need to show the machine automatic placement picks and what it costs.
#[model]
pub struct CloudPlan {
    /// Cheapest first.
    pub quotes: Vec<QuoteView>,
    /// Memory a machine needs beside the server's.
    pub overhead_mb: u32,
}

/// The owner's automatic placement options, or `None` without cloud accounts or with clouds off.
pub async fn plan(ctx: &Ctx, owner_id: &str) -> Result<Option<CloudPlan>> {
    let Some(service) = ctx.state::<Clouds>().service.clone() else { return Ok(None) };
    let quotes = service.quotes(owner_id).await?;
    if quotes.is_empty() {
        return Ok(None);
    }
    let spending = service.spending(owner_id).await?;
    let left = |account_id: &str| spending.accounts.iter().find(|spend| spend.account_id == account_id)?.left;
    Ok(Some(CloudPlan {
        quotes: quotes
            .into_iter()
            .map(|quote| {
                let credits_left = left(&quote.account_id);
                QuoteView::new(quote, credits_left)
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
