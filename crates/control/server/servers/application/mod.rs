//! Use cases of servers: create one from an egg, change its settings, list, read and delete.

mod settings;

use std::sync::Arc;

use demand_eggs::Egg;
use voltrs::{Error, Result};

pub use settings::{DEFAULT_MEMORY_MB, MAX_MEMORY_MB, MIN_MEMORY_MB, ServerDraft, owner_editable, variable_field};

use crate::app::now;
use crate::auth::domain::{Role, User};
use crate::servers::domain::{Server, ServerPage, ServerRepository, ServerState};

pub struct ServerService {
    servers: Arc<dyn ServerRepository>,
}

impl ServerService {
    pub fn new(servers: Arc<dyn ServerRepository>) -> Self {
        Self { servers }
    }

    pub async fn create(&self, owner: &User, egg: &Egg, draft: ServerDraft) -> Result<Server> {
        let settings = draft.settle(egg, &[])?;
        let created = now();
        let server = Server {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            name: settings.name,
            egg_id: egg.id.to_string(),
            egg_name: egg.name.clone(),
            image: settings.image,
            memory_mb: settings.memory_mb,
            variables: settings.variables,
            state: ServerState::Archived,
            created_at: created,
            updated_at: created,
        };
        self.servers.save(&server).await?;
        Ok(server)
    }

    /// Applies new settings. `egg` is `None` when the egg left the catalogue, and then nothing can change.
    pub async fn update(&self, server: Server, egg: Option<&Egg>, draft: ServerDraft) -> Result<Server> {
        let egg = egg.ok_or_else(|| {
            Error::bad_request("This server's egg is no longer in the catalogue; an admin has to import it again.")
        })?;
        let settings = draft.settle(egg, &server.variables)?;
        let server = Server {
            name: settings.name,
            egg_name: egg.name.clone(),
            image: settings.image,
            memory_mb: settings.memory_mb,
            variables: settings.variables,
            updated_at: now(),
            ..server
        };
        self.servers.save(&server).await?;
        Ok(server)
    }

    /// The server if `viewer` owns it or is an admin; others get the same 404 as for a missing server.
    pub async fn visible(&self, viewer: &User, id: &str) -> Result<Server> {
        match self.servers.get(id).await? {
            Some(server) if server.owner_id == viewer.id || viewer.role == Role::Admin => Ok(server),
            _ => Err(Error::not_found()),
        }
    }

    pub async fn list(&self, owner: &User, offset: u64, limit: u64) -> Result<ServerPage> {
        self.servers.list(&owner.id, offset, limit).await
    }

    pub async fn delete(&self, server: &Server) -> Result<()> {
        self.servers.delete(&server.id).await
    }
}
