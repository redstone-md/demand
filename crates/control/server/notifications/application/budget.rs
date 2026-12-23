//! Credits running out. Nothing happens at the moment they do, since spending grows with time, so the ticker
//! looks at the accounts that have channels.

use voltrs::Result;

use super::{Credits, NotificationService};
use crate::app::now;
use crate::notifications::domain::{Event, What};

/// Credits are nearly used when less than this share is left.
const LOW: f64 = 0.2;
/// Credits that expired longer ago are old news to someone who connects a channel now.
const RECENT: i64 = 7 * 24 * 3600;

impl NotificationService {
    pub async fn check_budgets(&self) -> Result<()> {
        for owner_id in self.channels.owners().await? {
            for credits in self.world()?.credits(&owner_id).await? {
                let Some(what) = worn(&credits, now()) else { continue };
                // New credits are a new budget, which may run low again.
                let id = format!("{}:{}", credits.account_id, credits.set_at);
                self.deliver(&Event::cloud(&owner_id, &id, &credits.name, what)).await?;
            }
        }
        Ok(())
    }
}

/// What there is to say about the credits at `at`.
fn worn(credits: &Credits, at: i64) -> Option<What> {
    // Zero credits are a way to keep Demand from creating machines, not a budget that was used.
    if credits.credits <= 0.0 || credits.expires_at.is_some_and(|expired| expired < at - RECENT) {
        return None;
    }
    if credits.left <= 0.0 {
        Some(What::BudgetSpent)
    } else if credits.left < credits.credits * LOW {
        Some(What::BudgetLow { left: credits.left, credits: credits.credits })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credits_are_worth_a_word_when_low_spent_or_just_expired() {
        let credits = |credits, left, expires_at| Credits {
            account_id: "a".into(),
            name: "AWS".into(),
            credits,
            left,
            set_at: 0,
            expires_at,
        };
        let at = 100 * 24 * 3600;
        assert_eq!(worn(&credits(100.0, 50.0, None), at), None);
        assert_eq!(worn(&credits(100.0, 19.0, None), at), Some(What::BudgetLow { left: 19.0, credits: 100.0 }));
        assert_eq!(worn(&credits(100.0, 0.0, Some(at - 60)), at), Some(What::BudgetSpent));
        assert_eq!(worn(&credits(100.0, 0.0, Some(0)), at), None, "expired long ago");
        assert_eq!(worn(&credits(0.0, 0.0, None), at), None);
    }
}
