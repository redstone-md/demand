//! Who asks for a start, and what that lets it do.

use crate::access::domain::{Actor, Capability};
use crate::machines::domain::ConsoleEvent;
use crate::servers::domain::Server;

/// Who asks for a start.
#[derive(Clone)]
pub struct Starter {
    /// The name consoles show.
    pub name: String,
    /// `None` for a player at a bridge or a restart after a crash: the owner set those up, so they act for them.
    pub actor: Option<Actor>,
    /// Whether a start without an actor may create a cloud machine, as the owner allowed the bridge.
    pub create_machine: bool,
    /// Which attempt this is, such as `1/3`, when the server is started again after a crash.
    pub restart: Option<String>,
}

impl Starter {
    /// What the console calls the start.
    pub fn event(&self) -> ConsoleEvent {
        match (&self.restart, &self.actor) {
            (Some(_), _) => ConsoleEvent::Restart,
            (None, Some(_)) => ConsoleEvent::Start,
            (None, None) => ConsoleEvent::Join,
        }
    }

    /// Whether the start may create a cloud machine. It is billed to the owner, so only they, someone managing
    /// their clouds, or a bridge they allowed to creates one. A server its owner keeps in the cloud can start
    /// nowhere else, so whoever may start it creates its machine.
    pub fn may_create(&self, server: &Server) -> bool {
        match &self.actor {
            Some(actor) => server.auto_cloud || actor.can(&server.owner_id, Capability::CloudsManage, None),
            None => self.create_machine,
        }
    }

    /// Whether they may use `capability` on `other` while they start `server`. Without an actor the owner of
    /// `server` stands behind the start, and their word counts for their own servers only.
    pub(super) fn can(&self, capability: Capability, other: &Server, server_owner: &str) -> bool {
        match &self.actor {
            Some(actor) => actor.can(&other.owner_id, capability, Some(&other.id)),
            None => other.owner_id == server_owner,
        }
    }
}
