//! Spot prices as the cloud reports them now, kept for a while: pages and the meter ask often, and every
//! question is a call to the owner's cloud.

use std::sync::Arc;
use std::time::{Duration, Instant};

use demand_providers::SpotRate;
use moka::sync::Cache;
use voltrs::log;

use super::CloudService;
use crate::clouds::domain::CloudAccount;

/// Spot prices move a few times a day.
const FRESH: Duration = Duration::from_secs(10 * 60);
/// A refused or failed question is asked again sooner, in case its cause was fixed.
const RETRY: Duration = Duration::from_secs(60);
/// A page must not wait for a slow cloud.
const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_ACCOUNTS: u64 = 1_000;

/// The rates of an account's region; `None` when its cloud would not tell.
type Rates = Option<Arc<Vec<SpotRate>>>;

pub(super) struct RateCache(Cache<String, Rates>);

struct Expiry;

impl moka::Expiry<String, Rates> for Expiry {
    fn expire_after_create(&self, _: &String, rates: &Rates, _: Instant) -> Option<Duration> {
        Some(if rates.is_some() { FRESH } else { RETRY })
    }
}

impl Default for RateCache {
    fn default() -> Self {
        Self(Cache::builder().max_capacity(MAX_ACCOUNTS).expire_after(Expiry).build())
    }
}

/// The hourly price of a spot machine: of its zone when known, else of the region's dearest zone, because the
/// cloud picks the zone at launch and an estimate should not promise too little.
fn pick(rates: &[SpotRate], machine_type: &str, zone: &str) -> Option<f64> {
    let of_type = || rates.iter().filter(|rate| rate.machine_type == machine_type);
    of_type()
        .find(|rate| rate.zone.as_deref() == Some(zone))
        .map(|rate| rate.running_per_hour)
        .or_else(|| of_type().map(|rate| rate.running_per_hour).max_by(f64::total_cmp))
}

impl CloudService {
    /// What a spot machine of `machine_type` costs per hour now; `None` when the account may not read spot
    /// prices, or its region does not sell the type as spot.
    pub async fn spot_price(&self, account: &CloudAccount, machine_type: &str, zone: &str) -> Option<f64> {
        pick(&self.spot_rates(account).await?, machine_type, zone)
    }

    async fn spot_rates(&self, account: &CloudAccount) -> Rates {
        if let Some(known) = self.rates.0.get(&account.id) {
            return known;
        }
        let asked = match self.provider(account) {
            Ok(provider) => tokio::time::timeout(TIMEOUT, async move { provider.spot_rates().await }).await,
            Err(error) => {
                log::error(&format!("cloud account {}: {}", account.id, error.message()));
                return None;
            }
        };
        let rates = match asked {
            Ok(Ok(rates)) => Some(Arc::new(rates)),
            Ok(Err(error)) => {
                log::warn(&format!("cloud account {}: no spot prices: {error}", account.id));
                None
            }
            Err(_) => {
                log::warn(&format!("cloud account {}: spot prices took longer than {TIMEOUT:?}", account.id));
                None
            }
        };
        self.rates.0.insert(account.id.clone(), rates.clone());
        rates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_pays_its_own_zone_and_a_quote_shows_the_dearest() {
        let rate = |zone: &str, running_per_hour| SpotRate {
            machine_type: "t3.small".into(),
            zone: Some(zone.into()),
            running_per_hour,
        };
        let rates = [rate("a", 0.011), rate("b", 0.014)];
        assert_eq!(pick(&rates, "t3.small", "a"), Some(0.011));
        assert_eq!(pick(&rates, "t3.small", ""), Some(0.014));
        assert_eq!(pick(&rates, "t3.large", ""), None);
    }
}
