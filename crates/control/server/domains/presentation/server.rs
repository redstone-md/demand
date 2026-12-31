//! The Domain field of a server's settings: its name in one of the owner's zones, and the records' state.

use voltrs::prelude::*;

use super::views::{DomainPanel, DomainWay, ServerDomainView, ZoneChoice};
use crate::access::domain::Capability;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::domains::Domains;
use crate::domains::application::{NameDraft, Which};
use crate::domains::domain::{BY_COUNTRY, MAX_NAMES};
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

#[model]
pub struct SaveServerDomain {
    /// The server.
    pub id: String,
    pub zone_id: String,
    pub name: String,
    /// Which of its names to change; "new" adds one, and without it the first one is meant.
    #[serde(default)]
    pub domain: Option<String>,
    /// The further bridge the name leads to, or `country` for each player's own by the countries of the bridges; empty for the server's own address. Left out, it stays as it is.
    #[serde(default)]
    pub leads_to: Option<String>,
}

#[model]
pub struct RemoveServerDomain {
    pub id: String,
    /// Which of its names; without it the first one.
    #[serde(default)]
    pub domain: Option<String>,
}

/// The server's domain panel; `None` when domains are off on this instance, or when its storage cannot be
/// read, which is logged: the server's pages must still open.
pub async fn panel(ctx: &Ctx, server: &Server) -> Option<DomainPanel> {
    let service = ctx.state::<Domains>().service().ok()?;
    let read = async {
        let zones: Vec<_> = service.zones(&server.owner_id).await?.into_iter().map(|item| item.zone).collect();
        let own = service.target(&server.id, None).await?;
        let mut ways = vec![(DomainWay::new(None, None, &own, server.port), own)];
        let machines = &ctx.state::<Machines>().service;
        for bridge in ctx.state::<Bridges>().service.extras(&server.id).await? {
            let machine = machines.get(&bridge.machine_id).await?.map(|machine| machine.name);
            let target = service.target(&server.id, bridge.extra.as_deref()).await?;
            let way = DomainWay::new(bridge.extra, machine, &target, server.port);
            ways.push((DomainWay { countries: bridge.countries, ..way }, target));
        }
        if ways.len() > 1 {
            let by_country = service.target(&server.id, Some(BY_COUNTRY)).await?;
            ways.push((DomainWay::new(Some(BY_COUNTRY.to_owned()), None, &by_country, server.port), by_country));
        }
        let names = service.assignments(&server.id).await?.into_iter().map(|(mut domain, zone)| {
            let way = ways.iter().find(|(way, _)| way.id == domain.leads_to);
            if way.is_none() {
                domain.leads_to = None;
            }
            ServerDomainView::new(domain, &zone, &way.unwrap_or(&ways[0]).1)
        });
        Ok::<_, Error>(DomainPanel {
            zones: zones.iter().map(ZoneChoice::from).collect(),
            names: names.collect(),
            services: ways[0].1.services.clone(),
            max_names: MAX_NAMES,
            ways: ways.into_iter().map(|(way, _)| way).collect(),
        })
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
    let id = match input.domain.as_deref() {
        Some("new") => Which::New,
        id => id.into(),
    };
    let leads_to = match (input.leads_to, id) {
        (Some(way), _) => Some(way).filter(|way| !way.is_empty()),
        (None, Which::New) => None,
        (None, id) => service.leads_to(&server.id, id).await?,
    };
    let bridges = &ctx.state::<Bridges>().service;
    let known = match leads_to.as_deref() {
        None => true,
        Some(BY_COUNTRY) => !bridges.extras(&server.id).await?.is_empty(),
        Some(way) => bridges.extra_address(&server.id, way).await?.is_some(),
    };
    if !known {
        return Err(Error::validation([("leadsTo", "Choose one of the server's bridges.".to_owned())]));
    }
    let draft = NameDraft { id, zone_id: &input.zone_id, name: &input.name, leads_to: leads_to.as_deref() };
    let (domain, zone) = service.assign(&server.id, draft).await?;
    let target = service.target(&server.id, leads_to.as_deref()).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "domain");
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(ServerDomainView::new(domain, &zone, &target))
}

#[action(guard = signed_in)]
async fn remove_server_domain(ctx: Ctx, input: RemoveServerDomain) -> Result<crate::app::Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Domains>().service()?.unassign(&server.id, input.domain.as_deref()).await?;
    audit(&ctx, &server, ConsoleEvent::Settings, "domain");
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    Ok(crate::app::Notice { message: "Removed the server's records.".to_owned() })
}
