//! The firewall rule for game ports, shared by every machine Demand creates in a project.

use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use super::MANAGED;
use super::api::Api;
use crate::{ProviderError, Result};

/// The rule's name, and the network tag that puts a machine behind it.
pub const RULE: &str = "demand-game-servers";
/// Firewall rules have no labels, so the description says whose this one is.
const DESCRIPTION: &str = "Created by Demand: opens game ports on its machines";
const PORTS: &str = "1024-65535";
const LIMIT: Duration = Duration::from_secs(30);

#[derive(Deserialize)]
struct Firewall {
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct Instances {
    #[serde(default)]
    items: std::collections::HashMap<String, ZoneInstances>,
}

#[derive(Deserialize)]
struct ZoneInstances {
    #[serde(default)]
    instances: Vec<serde_json::Value>,
}

/// Whether the key may read firewall rules, which needs its own role.
pub async fn check(api: &Api) -> Result<()> {
    find(api).await.map(drop)
}

/// Creates the rule when the project has none. An existing one is kept as it is, so ports its owner narrowed
/// stay narrow.
pub async fn game_ports(api: &Api) -> Result<()> {
    if find(api).await?.is_some() {
        return Ok(());
    }
    let rule = json!({
        "name": RULE,
        "description": DESCRIPTION,
        "network": "global/networks/default",
        "direction": "INGRESS",
        "sourceRanges": ["0.0.0.0/0"],
        "targetTags": [RULE],
        "allowed": [{ "IPProtocol": "tcp", "ports": [PORTS] }, { "IPProtocol": "udp", "ports": [PORTS] }],
    });
    let created = match api.post("global/firewalls", Some(&rule)).await {
        Ok(operation) => api.settle("global", operation, LIMIT).await,
        Err(error) => Err(error),
    };
    match created {
        // Two machines created at once: the other one's rule serves both.
        Err(ProviderError::Api(_)) if find(api).await?.is_some() => Ok(()),
        Err(ProviderError::Gone) => Err(ProviderError::Unsupported(
            "The project has no network named default. Create it in VPC networks.".into(),
        )),
        other => other,
    }
}

/// Deletes the rule if Demand made it and no machine of Demand's is left in the project.
pub async fn forget(api: &Api) -> Result<()> {
    if find(api).await?.is_none_or(|rule| rule.description != DESCRIPTION) {
        return Ok(());
    }
    let (label, value) = MANAGED;
    let left: Instances = api.get(&format!("aggregated/instances?filter=labels.{label}%3D{value}")).await?;
    if left.items.values().any(|zone| !zone.instances.is_empty()) {
        return Ok(());
    }
    let operation = api.delete(&format!("global/firewalls/{RULE}")).await?;
    api.settle("global", operation, LIMIT).await
}

async fn find(api: &Api) -> Result<Option<Firewall>> {
    match api.get(&format!("global/firewalls/{RULE}")).await {
        Ok(rule) => Ok(Some(rule)),
        Err(ProviderError::Gone) => Ok(None),
        Err(error) => Err(error),
    }
}
