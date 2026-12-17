//! What pages show of a server. Variable values stay on the server: the forms take them from `EggForm`,
//! which leaves out the variables the egg hides from owners.

use voltrs::prelude::*;

use crate::servers::domain::{Server, ServerState};

#[model]
pub struct ServerView {
    pub id: String,
    pub name: String,
    pub egg_id: String,
    pub egg_name: String,
    pub image: String,
    pub memory_mb: u32,
    pub state: ServerState,
    /// Unix seconds.
    pub created_at: i64,
    pub updated_at: i64,
}

impl From<Server> for ServerView {
    fn from(server: Server) -> Self {
        Self {
            id: server.id,
            name: server.name,
            egg_id: server.egg_id,
            egg_name: server.egg_name,
            image: server.image,
            memory_mb: server.memory_mb,
            state: server.state,
            created_at: server.created_at,
            updated_at: server.updated_at,
        }
    }
}
