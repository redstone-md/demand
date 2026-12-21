//! How a cloud machine is bought.

use voltrs::prelude::*;

/// On-demand keeps running until Demand stops it; spot is cheaper, and the cloud may take it back.
#[model]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Market {
    #[default]
    OnDemand,
    Spot,
}

impl Market {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::OnDemand => "ondemand",
            Self::Spot => "spot",
        }
    }

    pub fn parse(value: &str) -> Self {
        if value == "spot" { Self::Spot } else { Self::OnDemand }
    }

    pub fn is_spot(self) -> bool {
        self == Self::Spot
    }
}

impl From<Market> for demand_providers::Market {
    fn from(market: Market) -> Self {
        match market {
            Market::OnDemand => Self::OnDemand,
            Market::Spot => Self::Spot,
        }
    }
}
