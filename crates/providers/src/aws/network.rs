//! The security group of game machines: every port from 1024 up, TCP and UDP, open to players. The agent
//! dials out to the gateway, so nothing else is open, not even SSH.

use aws_sdk_ec2::Client;
use aws_sdk_ec2::config::http::HttpResponse;
use aws_sdk_ec2::error::{ProvideErrorMetadata, SdkError};
use aws_sdk_ec2::operation::create_security_group::CreateSecurityGroupError;
use aws_sdk_ec2::types::{Filter, IpPermission, IpRange, Ipv6Range};

use super::api;
use crate::{ProviderError, Result};

const GROUP: &str = "demand-game-servers";
const FIRST_PORT: i32 = 1024;

/// The id of the group in the default VPC, created the first time. A protocol with no rule at all gets
/// the game ports, which repairs a group left bare by a failed first call; rules an operator narrowed
/// are kept.
pub async fn game_ports(client: &Client) -> Result<String> {
    let vpc = default_vpc(client).await?;
    let (id, ruled) = match find(client, &vpc).await? {
        Some(found) => found,
        None => match create(client, &vpc).await {
            Ok(id) => (id, Vec::new()),
            // Another machine created it meanwhile.
            Err(error) if error.code() == Some("InvalidGroup.Duplicate") => {
                find(client, &vpc).await?.ok_or_else(|| ProviderError::Api("the security group vanished".into()))?
            }
            Err(error) => return Err(api(*error)),
        },
    };
    // One call per protocol: a duplicate TCP rule must not hide a missing UDP one.
    for protocol in ["tcp", "udp"].into_iter().filter(|protocol| !ruled.iter().any(|ruled| ruled == protocol)) {
        let allowed =
            client.authorize_security_group_ingress().group_id(&id).ip_permissions(open(protocol)).send().await;
        if let Err(error) = allowed
            && error.code() != Some("InvalidPermission.Duplicate")
        {
            return Err(api(error));
        }
    }
    Ok(id)
}

/// The default VPC, where instances launched without a subnet go.
async fn default_vpc(client: &Client) -> Result<String> {
    let vpcs = client
        .describe_vpcs()
        .filters(Filter::builder().name("is-default").values("true").build())
        .send()
        .await
        .map_err(api)?;
    vpcs.vpcs().iter().find_map(|vpc| vpc.vpc_id()).map(str::to_owned).ok_or_else(|| {
        ProviderError::Unsupported("the region has no default VPC; create one in the VPC console".into())
    })
}

/// The group's id and the protocols it already has inbound rules for.
async fn find(client: &Client, vpc: &str) -> Result<Option<(String, Vec<String>)>> {
    let found = client
        .describe_security_groups()
        .filters(Filter::builder().name("group-name").values(GROUP).build())
        .filters(Filter::builder().name("vpc-id").values(vpc).build())
        .send()
        .await
        .map_err(api)?;
    Ok(found.security_groups().iter().find_map(|group| {
        let protocols =
            group.ip_permissions().iter().filter_map(|rule| rule.ip_protocol()).map(str::to_owned).collect();
        group.group_id().map(|id| (id.to_owned(), protocols))
    }))
}

async fn create(
    client: &Client,
    vpc: &str,
) -> std::result::Result<String, Box<SdkError<CreateSecurityGroupError, HttpResponse>>> {
    let created = client
        .create_security_group()
        .group_name(GROUP)
        .vpc_id(vpc)
        .description("Game ports of machines run by Demand")
        .send()
        .await
        .map_err(Box::new)?;
    Ok(created.group_id().unwrap_or_default().to_owned())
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
