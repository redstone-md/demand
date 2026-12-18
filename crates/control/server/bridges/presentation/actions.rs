//! The bridge form of a server's settings. It needs the server's settings capability and uses the owner's machines.

use voltrs::prelude::*;

use crate::access::domain::Capability;
use crate::app::Notice;
use crate::auth::presentation::guards::signed_in;
use crate::bridges::Bridges;
use crate::bridges::application::BridgeDraft;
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
}

#[action(guard = signed_in)]
async fn update_server_bridge(ctx: Ctx, input: UpdateServerBridge) -> Result<Notice> {
    let server = server_for(&ctx, &input.id, Capability::ServerSettings).await?;
    let draft = BridgeDraft {
        machine: input.machine,
        port: input.port,
        transport: input.transport,
        links: input.links,
        proxy_protocol: input.proxy_protocol == "on",
        public_host: input.public_host,
    };
    let bridge = ctx.state::<Bridges>().service.configure(&server, draft).await?;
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
