//! What a cloud offers and what it costs: machine types, regions and estimated prices.

/// A processor family; images and machine types are per architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    Amd64,
    Arm64,
}

/// A machine type the owner can pick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub name: &'static str,
    pub cpus: u32,
    pub memory_mb: u32,
    pub arch: Arch,
}

/// An estimated on-demand price in US dollars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Price {
    /// Per hour while the machine runs, its address included.
    pub running_per_hour: f64,
    /// Per GB of disk and month, billed while the machine runs and while it sleeps.
    pub disk_gb_per_month: f64,
}

impl Price {
    /// What `disk_gb` of disk costs per hour, running or not.
    pub fn disk_per_hour(&self, disk_gb: u32) -> f64 {
        self.disk_gb_per_month * f64::from(disk_gb) / HOURS_PER_MONTH
    }
}

/// What a spot machine costs in one zone, in US dollars.
#[derive(Clone, Debug, PartialEq)]
pub struct SpotRate {
    pub machine_type: String,
    /// `None` when the whole region has one price.
    pub zone: Option<String>,
    /// Per hour while the machine runs, its address included.
    pub running_per_hour: f64,
}

/// What a cloud offers, known without an account.
pub struct Catalog {
    /// Regions an account can be connected in.
    pub regions: &'static [&'static str],
    /// Machine types for game servers, in every region that has them.
    pub offers: &'static [Offer],
    /// The smallest root disk its system image fits on.
    pub min_disk_gb: u32,
    /// The date of the built-in price list, `YYYY-MM-DD`.
    pub priced_on: &'static str,
    /// The estimated price of a type in a region; `None` where the region does not have it.
    pub price: fn(&str, &Offer) -> Option<Price>,
}

impl Catalog {
    pub fn offer(&self, name: &str) -> Option<&'static Offer> {
        self.offers.iter().find(|offer| offer.name == name)
    }

    /// The types `region` has, with their prices.
    pub fn priced(&self, region: &str) -> impl Iterator<Item = (&'static Offer, Price)> {
        self.offers.iter().filter_map(move |offer| (self.price)(region, offer).map(|price| (offer, price)))
    }
}

/// The month cloud price lists use.
pub const HOURS_PER_MONTH: f64 = 730.0;
