//! Estimated prices of Compute Engine. Google's price API needs a key of another kind than the service account
//! Demand has, so this is a copy of its price list on [`PRICED_ON`], spot included; spot prices change up to
//! once a day.

use super::offers::OFFERS;
use crate::{Arch, Offer, Price, SpotRate};

pub const PRICED_ON: &str = "2026-12-17";
/// An address in use.
const ADDRESS_PER_HOUR: f64 = 0.005;

const ABC: &[&str] = &["a", "b", "c"];
const ABCF: &[&str] = &["a", "b", "c", "f"];
const BCD: &[&str] = &["b", "c", "d"];
const BC: &[&str] = &["b", "c"];

/// One region's prices in US dollars. Every E2 type costs a fixed multiple of e2-medium.
struct Region {
    name: &'static str,
    zones: &'static [&'static str],
    hour: f64,
    spot_hour: f64,
    /// Balanced persistent disk, per GB and month.
    disk: f64,
    arm: Option<Arm>,
}

/// T2A, priced per t2a-standard-1, with the zones that have it.
struct Arm {
    hour: f64,
    spot_hour: f64,
    zones: &'static [&'static str],
}

const fn region(
    name: &'static str,
    zones: &'static [&'static str],
    hour: f64,
    spot_hour: f64,
    disk: f64,
    arm: Option<Arm>,
) -> Region {
    Region { name, zones, hour, spot_hour, disk, arm }
}

#[rustfmt::skip]
const PRICES: &[Region] = &[
    region("europe-west1", BCD, 0.03686, 0.02072, 0.10, None),
    region("europe-west2", ABC, 0.04317, 0.01969, 0.12, None),
    region("europe-west3", ABC, 0.04317, 0.0259, 0.12, None),
    region("europe-west4", ABC, 0.03689, 0.02213, 0.11, Some(Arm { hour: 0.04044, spot_hour: 0.02415, zones: &["a", "b", "c"] })),
    region("europe-west6", ABC, 0.04389, 0.02047, 0.13, None),
    region("europe-west8", ABC, 0.03887, 0.02109, 0.116, None),
    region("europe-west9", ABC, 0.03887, 0.02293, 0.116, None),
    region("europe-north1", ABC, 0.03689, 0.01112, 0.11, None),
    region("europe-central2", ABC, 0.04054, 0.02159, 0.13, None),
    region("europe-southwest1", ABC, 0.03954, 0.02251, 0.12, None),
    region("me-west1", BC, 0.03686, 0.01966, 0.11, None),
    region("us-central1", ABCF, 0.03351, 0.02011, 0.10, Some(Arm { hour: 0.0385, spot_hour: 0.02173, zones: &["a", "b", "f"] })),
    region("us-east1", BCD, 0.03351, 0.02011, 0.10, None),
    region("us-east4", ABC, 0.03774, 0.02252, 0.11, None),
    region("us-west1", ABC, 0.03351, 0.02011, 0.10, None),
    region("us-west2", ABC, 0.04024, 0.01394, 0.12, None),
    region("northamerica-northeast1", ABC, 0.03689, 0.01439, 0.11, None),
    region("southamerica-east1", ABC, 0.05319, 0.01157, 0.15, None),
    region("asia-south1", ABC, 0.04024, 0.02414, 0.12, None),
    region("asia-northeast1", ABC, 0.04298, 0.02579, 0.13, None),
    region("asia-southeast1", ABC, 0.04133, 0.02481, 0.11, Some(Arm { hour: 0.04748, spot_hour: 0.0160, zones: &["b", "c"] })),
    region("australia-southeast1", ABC, 0.04754, 0.02853, 0.135, None),
];

/// The regions an account can be connected in, the order of the form.
pub static REGIONS: [&str; PRICES.len()] = {
    let mut names = [""; PRICES.len()];
    let mut at = 0;
    while at < PRICES.len() {
        names[at] = PRICES[at].name;
        at += 1;
    }
    names
};

/// How many base units of its family a type costs.
fn units(offer: &Offer) -> f64 {
    match (offer.arch, offer.name) {
        (Arch::Amd64, _) => f64::from(offer.memory_mb) / 4096.0,
        (Arch::Arm64, _) => f64::from(offer.cpus),
    }
}

fn find(name: &str) -> Option<&'static Region> {
    PRICES.iter().find(|region| region.name == name)
}

/// On-demand and spot rates of the type's base unit in the region, if it has the type.
fn base(region: &Region, arch: Arch) -> Option<(f64, f64)> {
    match arch {
        Arch::Amd64 => Some((region.hour, region.spot_hour)),
        Arch::Arm64 => region.arm.as_ref().map(|arm| (arm.hour, arm.spot_hour)),
    }
}

pub fn price(name: &str, offer: &Offer) -> Option<Price> {
    let region = find(name)?;
    let (hour, _) = base(region, offer.arch)?;
    Some(Price { running_per_hour: hour * units(offer) + ADDRESS_PER_HOUR, disk_gb_per_month: region.disk })
}

/// Spot rates of the region; every zone costs the same.
pub fn spot_rates(name: &str) -> Vec<SpotRate> {
    let Some(region) = find(name) else { return Vec::new() };
    let rate = |offer: &Offer| {
        let (_, spot) = base(region, offer.arch)?;
        let running_per_hour = spot * units(offer) + ADDRESS_PER_HOUR;
        Some(SpotRate { machine_type: offer.name.to_owned(), zone: None, running_per_hour })
    };
    OFFERS.iter().filter_map(rate).collect()
}

/// The full names of the zones that have the type.
pub fn zones(name: &str, arch: Arch) -> Vec<String> {
    let Some(region) = find(name) else { return Vec::new() };
    let letters = match arch {
        Arch::Amd64 => region.zones,
        Arch::Arm64 => region.arm.as_ref().map_or(&[][..], |arm| arm.zones),
    };
    letters.iter().map(|letter| format!("{name}-{letter}")).collect()
}

#[cfg(test)]
mod tests {
    use super::super::CATALOG;
    use super::*;

    #[test]
    fn types_are_priced_by_size_and_arm_only_where_it_exists() {
        let hourly = |region: &str, name: &str| {
            price(region, CATALOG.offer(name).unwrap()).map(|price| (price.running_per_hour * 1e5).round() / 1e5)
        };
        assert_eq!(hourly("us-central1", "e2-micro"), Some(0.01338));
        assert_eq!(hourly("us-central1", "e2-standard-2"), Some(0.07202));
        assert_eq!(hourly("us-central1", "t2a-standard-2"), Some(0.082));
        assert_eq!(hourly("europe-west1", "t2a-standard-2"), None);
        assert!(spot_rates("europe-west1").iter().all(|rate| !rate.machine_type.starts_with("t2a")));
        assert_eq!(zones("us-central1", Arch::Arm64), ["us-central1-a", "us-central1-b", "us-central1-f"]);
    }
}
