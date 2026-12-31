//! Further bridges of a server in its settings.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::bridges::application::ExtraDraft;
use crate::bridges::domain::Bridge;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;
use crate::servers::presentation::access::{audit, server_for};

/// A further way in to the server.
#[model]
pub struct ExtraBridgeView {
    pub id: String,
    pub machine_id: String,
    pub machine: String,
    pub online: bool,
    pub port: u16,
    pub links: u8,
    pub public_host: Option<String>,
    /// Codes of the countries a name that leads by country sends here.
    pub countries: Vec<String>,
    /// Where players reach it; `None` while its machine's address is unknown.
    pub host: Option<String>,
}

impl ExtraBridgeView {
    pub async fn list(ctx: &Ctx, server: &Server) -> Result<Vec<Self>> {
        let (service, machines) = (&ctx.state::<Bridges>().service, &ctx.state::<Machines>().service);
        let mut views = Vec::new();
        for Bridge { extra, machine_id, port, links, public_host, countries, .. } in service.extras(&server.id).await? {
            let id = extra.unwrap_or_default();
            let machine = machines.get(&machine_id).await?.map(|machine| machine.name).unwrap_or_default();
            let online = machines.live().status(&machine_id).is_some();
            let host = service.extra_address(&server.id, &id).await?.and_then(|address| address.host);
            views.push(Self { id, machine_id, machine, online, port, links, public_host, countries, host });
        }
        Ok(views)
    }
}

/// Fields are text, checked by the service; an empty `bridge` adds one.
#[model]
pub struct SaveExtraBridge {
    /// The server.
    pub id: String,
    #[serde(default)]
    pub bridge: String,
    pub machine: String,
    pub port: String,
    #[serde(default)]
    pub links: String,
    #[serde(default)]
    pub public_host: String,
    /// ISO 3166-1 codes with commas between them, such as `RU,BY`; left out, they stay as they are.
    #[serde(default)]
    pub countries: Option<String>,
}

#[model]
pub struct RemoveExtraBridge {
    /// The server.
    pub id: String,
    pub bridge: String,
}

#[action(guard = signed_in)]
async fn save_extra_bridge(ctx: Ctx, input: SaveExtraBridge) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let machine = ctx.state::<Machines>().service.get(input.machine.trim()).await?;
    let actor = current_actor(&ctx)?;
    let draft = ExtraDraft {
        lent: machine.is_some_and(|machine| actor.can(&machine.owner_id, Capability::MachinesManage, None)),
        id: input.bridge,
        machine: input.machine,
        port: input.port,
        links: input.links,
        public_host: input.public_host,
        countries: input.countries,
    };
    ctx.state::<Bridges>().service.save_extra(&server, draft).await?;
    changed(&ctx, &server);
    Ok(Notice { message: "Bridge saved.".into() })
}

#[action(guard = signed_in)]
async fn remove_extra_bridge(ctx: Ctx, input: RemoveExtraBridge) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    ctx.state::<Bridges>().service.remove_extra(&server, &input.bridge).await?;
    changed(&ctx, &server);
    Ok(Notice { message: "Bridge removed.".into() })
}

/// Names that lead to the bridge follow it, or the server's own address once it is gone.
fn changed(ctx: &Ctx, server: &Server) {
    audit(ctx, server, ConsoleEvent::Settings, "bridge");
    crate::domains::presentation::refresh_later(ctx, &server.id);
    ctx.revalidate_prefix(&format!("/servers/{}", server.id));
    ctx.revalidate_prefix("/machines");
}
