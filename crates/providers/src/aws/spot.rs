//! EC2 spot instances. Demand launches them from a persistent request that stops, not terminates, on an
//! interruption: only such an instance can sleep and wake, and its disk survives the interruption. The price
//! of that is a request which launches the instance again when it is gone, so a delete cancels it first.

use std::collections::HashMap;

use aws_sdk_ec2::Client;
use aws_sdk_ec2::primitives::DateTime;
use aws_sdk_ec2::types::{
    Filter, InstanceInterruptionBehavior, InstanceMarketOptionsRequest, InstanceType, MarketType, SpotInstanceRequest,
    SpotInstanceState, SpotInstanceType, SpotMarketOptions,
};

use super::{MACHINE_TAG, OFFERS, api, prices};
use crate::{Result, SpotRate};

/// The product whose price an Ubuntu instance in a VPC pays.
const PRODUCT: &str = "Linux/UNIX";

pub fn market_options() -> InstanceMarketOptionsRequest {
    let spot = SpotMarketOptions::builder()
        .spot_instance_type(SpotInstanceType::Persistent)
        .instance_interruption_behavior(InstanceInterruptionBehavior::Stop)
        .build();
    InstanceMarketOptionsRequest::builder().market_type(MarketType::Spot).spot_options(spot).build()
}

/// The current price of every offered type in every zone that sells it as spot.
pub async fn rates(client: &Client) -> Result<Vec<SpotRate>> {
    // Asking from now on returns the last change before now, which is the price in effect.
    let now = DateTime::from(std::time::SystemTime::now());
    let mut pages = client
        .describe_spot_price_history()
        .set_instance_types(Some(OFFERS.iter().map(|offer| InstanceType::from(offer.name)).collect()))
        .product_descriptions(PRODUCT)
        .start_time(now)
        .into_paginator()
        .send();
    let mut latest: HashMap<(String, String), (DateTime, f64)> = HashMap::new();
    while let Some(page) = pages.next().await {
        for change in page.map_err(api)?.spot_price_history() {
            let (Some(kind), Some(zone), Some(at)) =
                (change.instance_type(), change.availability_zone(), change.timestamp())
            else {
                continue;
            };
            let Some(price) = change.spot_price().and_then(|price| price.parse::<f64>().ok()) else { continue };
            let entry = latest.entry((kind.as_str().to_owned(), zone.to_owned())).or_insert((*at, price));
            if entry.0 < *at {
                *entry = (*at, price);
            }
        }
    }
    let rate = |((machine_type, zone), (_, price)): (_, (_, f64))| SpotRate {
        machine_type,
        zone: Some(zone),
        running_per_hour: price + prices::PUBLIC_IPV4_PER_HOUR,
    };
    Ok(latest.into_iter().map(rate).collect())
}

/// Cancels every spot request made for a Demand machine and returns the instances they launched, which a
/// cancel leaves running.
pub async fn cancel(client: &Client, machine_id: &str) -> Result<Vec<String>> {
    let open: Vec<String> = requests(client, machine_id)
        .await?
        .iter()
        .filter(|request| !matches!(request.state(), Some(SpotInstanceState::Cancelled | SpotInstanceState::Closed)))
        .filter_map(|request| request.spot_instance_request_id().map(str::to_owned))
        .collect();
    if !open.is_empty() {
        client.cancel_spot_instance_requests().set_spot_instance_request_ids(Some(open)).send().await.map_err(api)?;
    }
    // Read after the cancel: a request that was open may have launched a replacement until then.
    let requests = requests(client, machine_id).await?;
    Ok(requests.iter().filter_map(|request| request.instance_id().map(str::to_owned)).collect())
}

async fn requests(client: &Client, machine_id: &str) -> Result<Vec<SpotInstanceRequest>> {
    let mut pages = client
        .describe_spot_instance_requests()
        .filters(Filter::builder().name(format!("tag:{MACHINE_TAG}")).values(machine_id).build())
        .into_paginator()
        .send();
    let mut found = Vec::new();
    while let Some(page) = pages.next().await {
        found.extend(page.map_err(api)?.spot_instance_requests.unwrap_or_default());
    }
    Ok(found)
}
