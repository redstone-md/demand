//! What pages show of a server. Variable values stay on the server: the forms take them from `EggForm`,
//! which leaves out the variables the egg hides from owners.

use voltrs::prelude::*;

use crate::machines::domain::ServerRun;
use crate::plugins::domain::{ContentKind, Software};
use crate::servers::domain::{Server, ServerState};

#[model]
pub struct ServerView {
    pub id: String,
    pub name: String,
    pub egg_id: String,
    pub egg_name: String,
    pub image: String,
    pub memory_mb: u32,
    pub machine_id: Option<String>,
    /// Placed in the owner's cheapest cloud; the machine is created at the first start.
    pub auto_placed: bool,
    pub port: u16,
    /// Where the server is on its machine; `None` without a machine or while the machine is offline.
    pub run: Option<ServerRun>,
    pub state: ServerState,
    /// Whether the server loads plugins or mods; `None` for software without extensions.
    pub content: Option<ContentKind>,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

impl ServerView {
    pub fn new(server: Server, run: Option<ServerRun>) -> Self {
        let content = Software::detect(&server.egg_name).map(Software::kind);
        Self {
            id: server.id,
            name: server.name,
            egg_id: server.egg_id,
            egg_name: server.egg_name,
            image: server.image,
            memory_mb: server.memory_mb,
            machine_id: server.machine_id,
            auto_placed: server.auto_placed,
            port: server.port,
            run,
            state: server.state,
            content,
            created_at: server.created_at,
            updated_at: server.updated_at,
        }
    }
}
