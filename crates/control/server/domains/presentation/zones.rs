//! The Domains page: the owner's zones, with connect, token replacement and remove.

use voltrs::prelude::*;

use super::views::{ZoneChoice, ZoneView};
use crate::app::Notice;
use crate::auth::domain::User;
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::domains::Domains;

#[model]
struct DomainsPage {
    viewer: User,
    zones: Vec<ZoneView>,
    /// Why domains are off on this instance; `None` when they work.
    disabled: Option<String>,
}

#[model]
pub struct DnsToken {
    pub provider: String,
    pub token: String,
}

#[model]
pub struct DnsZoneChoices {
    pub zones: Vec<ZoneChoice>,
}

#[model]
pub struct ConnectDnsZone {
    pub provider: String,
    pub token: String,
    pub zone_id: String,
}

#[model]
pub struct ReplaceDnsToken {
    /// The connected zone.
    pub id: String,
    pub token: String,
}

#[model]
pub struct RemoveDnsZone {
    pub id: String,
    /// Deletes the records of servers named in the zone first.
    pub purge: Option<bool>,
}

#[loader("/domains", guard = signed_in)]
async fn domains(ctx: Ctx) -> Result<DomainsPage> {
    let viewer = current_user(&ctx)?;
    let Ok(service) = ctx.state::<Domains>().service() else {
        return Ok(DomainsPage { viewer, zones: Vec::new(), disabled: Some(super::super::DISABLED.to_owned()) });
    };
    let zones = service.zones(&viewer.id).await?.into_iter().map(ZoneView::from).collect();
    Ok(DomainsPage { viewer, zones, disabled: None })
}

/// The zones a token can edit, so the owner picks one; nothing is stored.
#[action(guard = signed_in)]
async fn list_dns_zones(ctx: Ctx, input: DnsToken) -> Result<DnsZoneChoices> {
    let zones = ctx.state::<Domains>().service()?.available_zones(&input.provider, &input.token).await?;
    Ok(DnsZoneChoices { zones: zones.into_iter().map(ZoneChoice::from).collect() })
}

#[action(guard = signed_in)]
async fn connect_dns_zone(ctx: Ctx, input: ConnectDnsZone) -> Result<Notice> {
    let owner = current_user(&ctx)?;
    let service = ctx.state::<Domains>().service()?;
    let zone = service.connect(&owner, &input.provider, &input.token, &input.zone_id).await?;
    ctx.revalidate_path("/domains");
    Ok(Notice { message: format!("Connected {}.", zone.name) })
}

/// Swaps a zone's token for one that still edits the same zone.
#[action(guard = signed_in)]
async fn replace_dns_token(ctx: Ctx, input: ReplaceDnsToken) -> Result<Notice> {
    let viewer = current_user(&ctx)?;
    let service = ctx.state::<Domains>().service()?;
    let zone = service.replace_token(&viewer, &input.id, &input.token).await?;
    ctx.revalidate_path("/domains");
    Ok(Notice { message: format!("Replaced the token of {}.", zone.name) })
}

#[action(guard = signed_in)]
async fn remove_dns_zone(ctx: Ctx, input: RemoveDnsZone) -> Result<Notice> {
    let viewer = current_user(&ctx)?;
    let service = ctx.state::<Domains>().service()?;
    let zone = service.remove_zone(&viewer, &input.id, input.purge.unwrap_or(false)).await?;
    ctx.revalidate_path("/domains");
    Ok(Notice { message: format!("Removed {}.", zone.name) })
}
