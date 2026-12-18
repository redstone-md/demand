//! The Domain field of a server's settings: its name in one of the owner's zones, and the records' state.

use voltrs::prelude::*;

use super::views::{DomainPanel, ServerDomainView};
use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::domains::Domains;
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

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

/// The server's domain panel; `None` when domains are off on this instance, or when its storage cannot be
/// read, which is logged: the server's pages must still open.
pub async fn panel(ctx: &Ctx, server: &Server) -> Option<DomainPanel> {
    let service = ctx.state::<Domains>().service().ok()?;
    let read = async {
        let zones: Vec<_> = service.zones(&server.owner_id).await?.into_iter().map(|item| item.zone).collect();
        let current = service.assignment(&server.id).await?.map(|(domain, zone)| ServerDomainView::new(domain, &zone));
        let target = service.target(&server.id).await?;
        Ok::<_, Error>(DomainPanel::new(&zones, current, target, server.port))
    };
    match read.await {
        Ok(panel) => Some(panel),
        Err(error) => {
            voltrs::log::error(&format!("server {}: domain panel not shown: {}", server.id, error.message()));
            None
        }
    }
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
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = ctx.state::<Domains>().service()?;
    let (domain, zone) = service.assign(&server.id, &input.zone_id, &input.name).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "domain");
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(ServerDomainView::new(domain, &zone))
}

#[action(guard = signed_in)]
async fn remove_server_domain(ctx: Ctx, input: RemoveServerDomain) -> Result<crate::app::Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Domains>().service()?.unassign(&server.id).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "domain");
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(crate::app::Notice { message: "Removed the server's records.".to_owned() })
}
