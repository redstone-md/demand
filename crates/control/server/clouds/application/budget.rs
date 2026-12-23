//! Credits and spending: what the owner entered, what the meter counted, and how long the rest lasts.

use time::{Date, Month};
use voltrs::Result;

use super::{CloudService, invalid};
use crate::access::domain::Actor;
use crate::app::now;
use crate::clouds::domain::{Budget, Usage, UsageKind};

const HOUR: i64 = 3_600;
const DAY: i64 = 24 * HOUR;
const MAX_CREDITS: f64 = 1_000_000.0;

/// What the credits form sends: an amount in dollars, empty to forget it, and an optional `YYYY-MM-DD`.
pub struct BudgetDraft {
    pub account_id: String,
    pub credits: String,
    pub expires: String,
}

/// Credits and spending of one account.
pub struct AccountSpend {
    pub account_id: String,
    pub name: String,
    pub credits: Option<f64>,
    /// Spent since the credits were entered, or in the last 30 days without credits.
    pub spent: f64,
    pub left: Option<f64>,
    pub expires_at: Option<i64>,
    /// When the credits were entered.
    pub set_at: Option<i64>,
}

/// The owner's spending across accounts, estimated from the meter.
pub struct Spending {
    pub accounts: Vec<AccountSpend>,
    pub last_week: f64,
    pub last_month: f64,
    /// The average spend per day over the last week, or over the time since the first machine.
    pub per_day: f64,
    /// What running machines and every disk cost per hour now.
    pub running_per_hour: f64,
    pub sleeping_per_hour: f64,
    /// Credits left on all accounts with credits.
    pub left: Option<f64>,
}

impl CloudService {
    /// Sets the credits of an account; an empty amount forgets them.
    pub async fn set_budget(&self, actor: &Actor, draft: BudgetDraft) -> Result<()> {
        let account = self.account(actor, &draft.account_id).await?;
        let credits = draft.credits.trim().replace(',', ".");
        if credits.is_empty() {
            return self.budgets.delete(&account.id).await;
        }
        let credits_usd = credits
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite() && (0.0..=MAX_CREDITS).contains(value))
            .ok_or_else(|| invalid("credits", "Enter the amount in dollars, such as 100."))?;
        let budget = Budget {
            account_id: account.id,
            owner_id: account.owner_id,
            credits_usd,
            expires_at: expiry(&draft.expires)?,
            set_at: now(),
        };
        self.budgets.put(&budget).await
    }

    pub async fn spending(&self, owner_id: &str) -> Result<Spending> {
        let at = now();
        let budgets = self.budgets.list(owner_id).await?;
        let since = budgets.iter().map(|budget| budget.set_at).fold(at - 30 * DAY, i64::min);
        let usage = self.usage.since(owner_id, since).await?;
        let total = |from: i64, spans: &mut dyn Iterator<Item = &Usage>| {
            spans.map(|span| span.cost(from, at)).fold(0.0, |sum, cost| sum + cost)
        };
        let accounts = self
            .accounts
            .list(owner_id)
            .await?
            .into_iter()
            .map(|account| {
                let budget = budgets.iter().find(|budget| budget.account_id == account.id);
                let from = budget.map_or(at - 30 * DAY, |budget| budget.set_at);
                let spent = total(from, &mut usage.iter().filter(|span| span.account_id == account.id));
                AccountSpend {
                    account_id: account.id,
                    name: account.name,
                    credits: budget.map(|budget| budget.credits_usd),
                    spent,
                    left: budget.map(|budget| match budget.expires_at {
                        Some(expires) if expires < at => 0.0,
                        _ => (budget.credits_usd - spent).max(0.0),
                    }),
                    expires_at: budget.and_then(|budget| budget.expires_at),
                    set_at: budget.map(|budget| budget.set_at),
                }
            })
            .collect::<Vec<_>>();
        let first = usage.iter().map(|span| span.started_at).min().unwrap_or(at);
        let window = (at - first).clamp(HOUR, 7 * DAY);
        let last_week = total(at - 7 * DAY, &mut usage.iter());
        let open = |kind: UsageKind| {
            usage
                .iter()
                .filter(|span| span.ended_at.is_none() && span.kind == kind)
                .map(|span| span.usd_per_hour)
                .fold(0.0, |sum, rate| sum + rate)
        };
        let left = accounts.iter().filter_map(|account| account.left).reduce(|a, b| a + b);
        Ok(Spending {
            last_week,
            last_month: total(at - 30 * DAY, &mut usage.iter()),
            per_day: total(at - window, &mut usage.iter()) * DAY as f64 / window as f64,
            running_per_hour: open(UsageKind::Running),
            sleeping_per_hour: open(UsageKind::Disk),
            left,
            accounts,
        })
    }
}

impl CloudService {
    /// The quotes of accounts that may still spend: an account whose entered credits are used up or expired
    /// is skipped, so an automatic start never runs past the budget the owner set. Accounts without
    /// credits entered are not capped.
    pub async fn affordable(&self, owner_id: &str) -> Result<Vec<super::Quote>> {
        let quotes = self.quotes(owner_id).await?;
        let spending = self.spending(owner_id).await?;
        let spent = |account_id: &str| {
            spending
                .accounts
                .iter()
                .any(|spend| spend.account_id == account_id && spend.left.is_some_and(|left| left <= 0.0))
        };
        let (affordable, spent): (Vec<_>, Vec<_>) = quotes.into_iter().partition(|quote| !spent(&quote.account_id));
        if affordable.is_empty() && !spent.is_empty() {
            return Err(voltrs::Error::bad_request(
                "The credits you entered for your clouds are used up or expired. Enter new credits on the Clouds page.",
            ));
        }
        Ok(affordable)
    }
}

/// The end of the given day, UTC, or `None` for an empty field.
fn expiry(value: &str) -> Result<Option<i64>> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let bad = || invalid("expires", "Pick the date the credits expire.");
    let mut parts = value.splitn(3, '-').map(|part| part.parse::<i32>().map_err(|_| bad()));
    let (year, month, day) =
        (parts.next().ok_or_else(bad)??, parts.next().ok_or_else(bad)??, parts.next().ok_or_else(bad)??);
    let month = u8::try_from(month).ok().and_then(|month| Month::try_from(month).ok()).ok_or_else(bad)?;
    let date = Date::from_calendar_date(year, month, u8::try_from(day).map_err(|_| bad())?).map_err(|_| bad())?;
    Ok(Some(date.midnight().assume_utc().unix_timestamp() + DAY - 1))
}
