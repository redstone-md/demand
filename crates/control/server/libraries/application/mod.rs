//! Use cases of libraries: create, change and delete one, and start its servers within its limit.

mod admission;
mod live;
mod settings;
mod slots;
#[cfg(test)]
mod tests;

use std::sync::{Arc, OnceLock};

use voltrs::{AppHandle, Error, Result};

pub use admission::{Launch, Started};
pub use live::Starter;
pub use settings::{LibraryDraft, MAX_RUNNING, SERVER_FIELD};

use admission::{Admission, Fleet};
use live::LiveFleet;

use crate::access::domain::{Actor, Capability};
use crate::app::now;
use crate::libraries::domain::{Capacity, Decision, Library, LibraryRepository, Occupant, Swap, decide, occupied};
use crate::servers::domain::Server;

/// The places of a library at one moment, as one viewer sees them.
pub struct Places {
    pub library: Library,
    /// Servers holding a place, those stopping for another one left out.
    pub occupants: Vec<Occupant>,
    fleet: LiveFleet,
}

impl Places {
    /// What starting `server` would come to now.
    pub async fn preview(&self, server: &Server) -> Result<Decision> {
        let memory = self.fleet.memory(&self.library, server).await?;
        let max_running = usize::try_from(self.library.max_running).unwrap_or(usize::MAX);
        let others: Vec<Occupant> = self.occupants.iter().filter(|other| other.id != server.id).cloned().collect();
        Ok(decide(Capacity { max_running, memory }, &others))
    }
}

pub struct LibraryService {
    libraries: Arc<dyn LibraryRepository>,
    admission: Admission,
    /// Set at start: the other modules' services are read through it.
    app: OnceLock<AppHandle>,
}

impl LibraryService {
    pub fn new(libraries: Arc<dyn LibraryRepository>) -> Self {
        Self { libraries, admission: Admission::default(), app: OnceLock::new() }
    }

    pub fn attach(&self, app: AppHandle) {
        let _ = self.app.set(app);
    }

    /// Starts `server` for `by`: at once, or after idle servers of its library made room. Every start goes
    /// through here, so the limit holds whoever asks. A server without a library starts as it always did.
    pub async fn start(&self, server: &Server, by: Starter) -> Result<Started> {
        let fleet = LiveFleet::new(self.app()?.clone(), by);
        match self.libraries.of_server(&server.id).await? {
            Some(library) => self.admission.start(fleet, &library, server).await,
            None => fleet.launch(server).await.map(Started::Now),
        }
    }

    /// Whether `server` could start now without another one stopping for it.
    pub async fn has_room(&self, server: &Server, by: Starter) -> Result<bool> {
        let Some(library) = self.of_server(&server.id).await? else { return Ok(true) };
        Ok(self.places(library, by).await?.preview(server).await? == Decision::Admit)
    }

    /// Calls off a start that waits for other servers to stop; false when none does.
    pub fn cancel(&self, server_id: &str) -> bool {
        self.admission.slots.cancel(server_id)
    }

    /// The swap in progress for the server, or its last one if it failed.
    pub fn swap(&self, server_id: &str) -> Option<Swap> {
        self.admission.slots.swap(server_id)
    }

    /// Who holds the library's places now, seen by `by`.
    pub async fn places(&self, library: Library, by: Starter) -> Result<Places> {
        let fleet = LiveFleet::new(self.app()?.clone(), by);
        let given = self.admission.slots.now();
        let members = fleet.members(&library).await?;
        let occupants = occupied(&members, &given.starting, &given.leaving, "");
        Ok(Places { library, occupants, fleet })
    }

    pub async fn of_server(&self, server_id: &str) -> Result<Option<Library>> {
        self.libraries.of_server(server_id).await
    }

    pub async fn server_ids(&self, id: &str) -> Result<Vec<String>> {
        self.libraries.servers(id).await
    }

    /// Every library of `owner_id`, by name.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<Library>> {
        self.libraries.owned_by(&[owner_id.to_owned()]).await
    }

    /// The actor's libraries and those of other owners they see at least one server of, by name.
    pub async fn list(&self, actor: &Actor) -> Result<Vec<Library>> {
        let mut owners = vec![actor.id().to_owned()];
        owners.extend(actor.reach(Capability::ServerView).map(|grant| grant.grantor_id.clone()));
        let mut seen = Vec::new();
        for library in self.libraries.owned_by(&owners).await? {
            if self.sees(actor, &library).await? {
                seen.push(library);
            }
        }
        Ok(seen)
    }

    /// The library if the actor may see it: they manage it, or see one of its servers.
    pub async fn get(&self, actor: &Actor, id: &str) -> Result<Library> {
        let library = self.libraries.get(id).await?.ok_or_else(Error::not_found)?;
        if self.sees(actor, &library).await? { Ok(library) } else { Err(Error::not_found()) }
    }

    /// The library if the actor may change it.
    pub async fn manageable(&self, actor: &Actor, id: &str) -> Result<Library> {
        let library = self.get(actor, id).await?;
        actor.require(&library.owner_id, MANAGE, None)?;
        Ok(library)
    }

    /// Creates a library of `owner_id` from a checked form.
    pub async fn create(&self, owner_id: &str, draft: LibraryDraft) -> Result<Library> {
        let at = now();
        let empty = Library {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner_id.to_owned(),
            name: String::new(),
            max_running: 1,
            machine_id: None,
            open_swap: false,
            created_at: at,
            updated_at: at,
        };
        self.update(empty, draft).await
    }

    /// Applies the form. A lower limit stops nothing by itself: the next start makes the room it needs.
    pub async fn update(&self, library: Library, draft: LibraryDraft) -> Result<Library> {
        let (library, servers) = self.settle(library, draft).await?;
        self.libraries.save(&library, &servers).await?;
        Ok(library)
    }

    pub async fn delete(&self, library: &Library) -> Result<()> {
        self.libraries.delete(&library.id).await
    }

    pub async fn forget_server(&self, server_id: &str) -> Result<()> {
        self.libraries.forget_server(server_id).await
    }

    async fn sees(&self, actor: &Actor, library: &Library) -> Result<bool> {
        if actor.can(&library.owner_id, MANAGE, None) {
            return Ok(true);
        }
        let servers = self.libraries.servers(&library.id).await?;
        Ok(servers.iter().any(|id| actor.can(&library.owner_id, Capability::ServerView, Some(id))))
    }

    fn app(&self) -> Result<&AppHandle> {
        self.app.get().ok_or_else(|| Error::internal("libraries are not started yet"))
    }
}

/// A library decides where and beside whom servers run, which are server settings; it needs them on every
/// server of the owner, since any of them can be added.
pub const MANAGE: Capability = Capability::ServerSettings;
