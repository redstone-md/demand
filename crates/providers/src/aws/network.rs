//! The security group of game machines: every port from 1024 up, TCP and UDP, open to players. The agent
//! dials out to the gateway, so nothing else is open, not even SSH.

use aws_sdk_ec2::Client;
use aws_sdk_ec2::types::{Filter, IpPermission, IpRange, Ipv6Range};

use super::api;
use crate::{ProviderError, Result};

const GROUP: &str = "demand-game-servers";
const FIRST_PORT: i32 = 1024;

/// The id of the group in the default VPC, created the first time.
pub async fn game_ports(client: &Client) -> Result<String> {
    let found = client
        .describe_security_groups()
        .filters(Filter::builder().name("group-name").values(GROUP).build())
        .send()
        .await
        .map_err(api)?;
    if let Some(id) = found.security_groups().iter().find_map(|group| group.group_id()) {
        return Ok(id.to_owned());
    }
    let created = client
        .create_security_group()
        .group_name(GROUP)
        .description("Game ports of machines run by Demand")
        .send()
        .await
        .map_err(api)?;
    let id = created.group_id().ok_or_else(|| ProviderError::Api("the security group has no id".into()))?.to_owned();
    client
        .authorize_security_group_ingress()
        .group_id(&id)
        .ip_permissions(open("tcp"))
        .ip_permissions(open("udp"))
        .send()
        .await
        .map_err(api)?;
    Ok(id)
}

fn open(protocol: &str) -> IpPermission {
    IpPermission::builder()
        .ip_protocol(protocol)
        .from_port(FIRST_PORT)
        .to_port(65535)
        .ip_ranges(IpRange::builder().cidr_ip("0.0.0.0/0").build())
        .ipv6_ranges(Ipv6Range::builder().cidr_ipv6("::/0").build())
        .build()
}
