//! The bridge form of a server's settings. It needs the server's settings capability and uses
//! the owner's machines, or those the one who saves the form manages.

use voltrs::prelude::*;

use super::join_cloud::may_spend;
use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::{current_actor, signed_in};
use crate::bridges::Bridges;
use crate::bridges::application::BridgeDraft;
use crate::machines::Machines;
use crate::machines::domain::ConsoleEvent;
use crate::servers::presentation::access::{audit, server_for};

/// Fields are text, checked by the service; an empty machine turns the bridge off.
#[model]
pub struct UpdateServerBridge {
    pub id: String,
    #[serde(default)]
    pub machine: String,
    #[serde(default)]
    pub port: String,
    #[serde(default)]
    pub transport: String,
    #[serde(default)]
    pub links: String,
    /// "on" or empty.
    #[serde(default)]
    pub proxy_protocol: String,
    #[serde(default)]
    pub public_host: String,
    /// "on" or empty; left out, it stays as it is.
    #[serde(default)]
    pub create_machine: Option<String>,
    /// `en` or `ru`; empty keeps the bridge's language.
    #[serde(default)]
    pub language: String,
}

#[action(guard = signed_in)]
async fn update_server_bridge(ctx: Ctx, input: UpdateServerBridge) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let service = &ctx.state::<Bridges>().service;
    let was_on = service.get(&server.id).await?.is_some_and(|bridge| bridge.create_machine);
    let create_machine = input.create_machine.map(|on| on == "on");
    if create_machine == Some(true) && !was_on {
        may_spend(&ctx, &server)?;
    }
    let machine = ctx.state::<Machines>().service.get(input.machine.trim()).await?;
    let actor = current_actor(&ctx)?;
    let draft = BridgeDraft {
        lent: machine.is_some_and(|machine| actor.can(&machine.owner_id, Capability::MachinesManage, None)),
        machine: input.machine,
        port: input.port,
        transport: input.transport,
        links: input.links,
        proxy_protocol: input.proxy_protocol == "on",
        create_machine: create_machine.unwrap_or_default(),
        public_host: input.public_host,
        language: input.language,
    };
    let bridge = service.configure(&server, draft).await?;
    if let (Some(on), Some(_)) = (create_machine, &bridge) {
        service.set_join_cloud(&server, on).await?;
    }
    audit(&ctx, &server, ConsoleEvent::Settings, "bridge");
    // Players now reach the server at the bridge, or at its machine again: its DNS records follow.
    crate::domains::presentation::refresh_later(&ctx, &server.id);
    for tab in ["", "/settings"] {
        ctx.revalidate_path(&format!("/servers/{}{tab}", server.id));
    }
    ctx.revalidate_prefix("/machines");
    let message = if bridge.is_some() { "Bridge saved." } else { "Bridge off." };
    Ok(Notice { message: message.into() })
}
