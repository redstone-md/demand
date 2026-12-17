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
}

impl From<Quote> for QuoteView {
    fn from(quote: Quote) -> Self {
        Self {
            account_name: quote.account_name,
            provider: quote.provider,
            region: quote.region,
            machine_type: quote.machine_type.into(),
            cpus: quote.cpus,
            memory_mb: quote.memory_mb,
            running_per_hour: quote.running_per_hour,
            disk_per_month: quote.disk_per_month,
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
    /// Credits left on the accounts that have credits entered.
    pub credits_left: Option<f64>,
}

/// The owner's automatic placement options, or `None` without cloud accounts or with clouds off.
pub async fn plan(ctx: &Ctx, owner_id: &str) -> Result<Option<CloudPlan>> {
    let Some(service) = ctx.state::<Clouds>().service.clone() else { return Ok(None) };
    let quotes = service.quotes(owner_id).await?;
    if quotes.is_empty() {
        return Ok(None);
    }
    let credits_left = service.spending(owner_id).await?.left;
    Ok(Some(CloudPlan {
        quotes: quotes.into_iter().map(QuoteView::from).collect(),
        overhead_mb: OVERHEAD_MB,
        credits_left,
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
