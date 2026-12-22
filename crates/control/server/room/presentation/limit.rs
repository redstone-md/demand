//! A limit as its pages show it: how many of its servers run, and which they are.

use voltrs::prelude::*;

use super::hint::{count, starter};
use crate::access::domain::{Actor, Capability};
use crate::access::presentation::owners::OwnerNames;
use crate::art::Art;
use crate::room::Room;
use crate::room::application::MANAGE;
use crate::room::domain::Limit;
use crate::servers::Servers;
use crate::servers::presentation::list::server_view;
use crate::servers::presentation::view::ServerView;

/// A limit with the servers the viewer may see.
#[model]
pub struct LimitView {
    pub id: String,
    pub name: String,
    pub max_running: u32,
    /// Its servers that run now, those the viewer may not see included.
    pub running: u32,
    pub open_swap: bool,
    pub servers: Vec<ServerView>,
    /// How many of its servers are not shared with the viewer.
    pub hidden: u32,
    /// The owner's name when it is not the viewer.
    pub owner: Option<String>,
    /// Whether the viewer may change or delete the limit.
    pub manage: bool,
}

impl LimitView {
    pub async fn of(ctx: &Ctx, actor: &Actor, names: &mut OwnerNames, limit: Limit) -> Result<Self> {
        let service = &ctx.state::<Room>().service;
        let mut servers = Vec::new();
        let mut hidden = 0;
        for id in service.server_ids(&limit.id).await? {
            let Some(server) = ctx.state::<Servers>().service.find(&id).await? else { continue };
            if !actor.can(&server.owner_id, Capability::ServerView, Some(&server.id)) {
                hidden += 1;
                continue;
            }
            let art = ctx.state::<Art>().service.view(ServerView::art_subject(&server)).await?;
            servers.push(server_view(ctx, actor, names, server, art).await?);
        }
        servers.sort_by_key(|server| server.name.to_lowercase());
        Ok(Self {
            running: count(service.running_under(&limit.id, starter(actor)).await?.len()),
            servers,
            hidden,
            owner: names.of(ctx, actor, &limit.owner_id).await?,
            manage: actor.can(&limit.owner_id, MANAGE, None),
            id: limit.id,
            name: limit.name,
            max_running: limit.max_running,
            open_swap: limit.open_swap,
        })
    }
}
