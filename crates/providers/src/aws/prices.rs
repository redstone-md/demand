//! Estimated on-demand prices, in US dollars, for planning and budgets. AWS publishes exact prices only
//! through its Pricing API, which needs other permissions than a game server key; these figures are
//! Linux on-demand rates in us-east-1, scaled by a regional factor, and an estimate is all Demand shows.

use crate::{Offer, Price};

/// Hourly price of each offer in us-east-1.
const BASE_PER_HOUR: &[(&str, f64)] = &[
    ("t3.micro", 0.0104),
    ("t3.small", 0.0208),
    ("t3.medium", 0.0416),
    ("t3.large", 0.0832),
    ("c7i-flex.large", 0.08479),
    ("m7i-flex.large", 0.09576),
    ("r7i.large", 0.1323),
    ("m7i-flex.xlarge", 0.19152),
    ("r7i.xlarge", 0.2646),
    ("t4g.small", 0.0168),
    ("t4g.medium", 0.0336),
    ("t4g.large", 0.0672),
];

/// How much a region costs relative to us-east-1, from the t3 rates of each region.
const REGION_FACTOR: &[(&str, f64)] = &[
    ("us-east-1", 1.0),
    ("us-east-2", 1.0),
    ("us-west-2", 1.0),
    ("ca-central-1", 1.11),
    ("sa-east-1", 1.62),
    ("eu-north-1", 1.04),
    ("eu-west-1", 1.09),
    ("eu-west-2", 1.13),
    ("eu-west-3", 1.13),
    ("eu-central-1", 1.15),
    ("eu-south-1", 1.13),
    ("ap-south-1", 1.07),
    ("ap-northeast-1", 1.31),
    ("ap-southeast-1", 1.27),
];

/// gp3 storage per GB and month in us-east-1.
const GP3_GB_MONTH: f64 = 0.08;
/// The public IPv4 address, charged per hour while the instance runs.
pub const PUBLIC_IPV4_PER_HOUR: f64 = 0.005;
/// When these figures were taken.
pub const PRICED_ON: &str = "2026-12-17";

/// The estimated price of `offer` in `region`; regions missing from the table count as the dearest.
pub fn price(region: &str, offer: &Offer) -> Price {
    let factor = lookup(REGION_FACTOR, region).unwrap_or(1.62);
    let compute = lookup(BASE_PER_HOUR, offer.name).unwrap_or(f64::MAX);
    Price { running_per_hour: compute * factor + PUBLIC_IPV4_PER_HOUR, disk_gb_per_month: GP3_GB_MONTH * factor }
}

fn lookup(table: &[(&str, f64)], key: &str) -> Option<f64> {
    table.iter().find(|(name, _)| *name == key).map(|(_, value)| *value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::aws::CATALOG;

    #[test]
    fn every_offer_and_region_has_a_price() {
        for offer in CATALOG.offers {
            assert!(lookup(BASE_PER_HOUR, offer.name).is_some(), "{}", offer.name);
        }
        for region in CATALOG.regions {
            assert!(lookup(REGION_FACTOR, region).is_some(), "{region}");
        }
    }
}
