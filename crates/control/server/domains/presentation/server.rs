//! The Domain field of a server's settings: its name in one of the owner's zones, and the records' state.

use voltrs::prelude::*;

use super::views::{DomainPanel, ServerDomainView};
use crate::auth::presentation::guards::{current_user, signed_in};
use crate::domains::Domains;
use crate::servers::Servers;
use crate::servers::domain::Server;

#[model]
pub struct SaveServerDomain {
    /// The server.
    pub id: String,
    pub zone_id: String,
    pub name: String,
}

#[model]
pub struct RemoveServerDomain {
    pub id: String,
}

/// The server's domain panel; `None` when domains are off on this instance.
pub async fn panel(ctx: &Ctx, server: &Server) -> Result<Option<DomainPanel>> {
    let Ok(service) = ctx.state::<Domains>().service() else { return Ok(None) };
    let zones: Vec<_> = service.zones(&server.owner_id).await?.into_iter().map(|item| item.zone).collect();
    let current = service.assignment(&server.id).await?.map(|(domain, zone)| ServerDomainView::new(domain, &zone));
    let target = service.target(&server.id).await?;
    Ok(Some(DomainPanel::new(&zones, current, target, server.port)))
}

/// Re-applies the server's records after the response, such as after its machine, port or bridge changed,
/// or after it was deleted; a server without a name costs nothing.
pub fn refresh_later(ctx: &Ctx, server_id: &str) {
    let Ok(service) = ctx.state::<Domains>().service() else { return };
    let (service, server_id) = (service.clone(), server_id.to_owned());
    ctx.spawn(async move {
        if let Err(error) = service.refresh(&server_id).await {
            voltrs::log::warn(&format!("server {server_id}: DNS records not updated: {}", error.message()));
        }
    });
}

#[action(guard = signed_in)]
async fn save_server_domain(ctx: Ctx, input: SaveServerDomain) -> Result<ServerDomainView> {
    let server = ctx.state::<Servers>().service.visible(&current_user(&ctx)?, &input.id).await?;
    let service = ctx.state::<Domains>().service()?;
    service.assign(&server.id, &input.zone_id, &input.name).await?;
    let (domain, zone) = service.assignment(&server.id).await?.ok_or_else(Error::not_found)?;
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(ServerDomainView::new(domain, &zone))
}

#[action(guard = signed_in)]
async fn remove_server_domain(ctx: Ctx, input: RemoveServerDomain) -> Result<crate::app::Notice> {
    let server = ctx.state::<Servers>().service.visible(&current_user(&ctx)?, &input.id).await?;
    ctx.state::<Domains>().service()?.unassign(&server.id).await?;
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(crate::app::Notice { message: "Removed the server's records.".to_owned() })
}
