//! The library form: its name, places, machine and servers, checked against the owner's machines and servers.

use std::collections::BTreeMap;

use voltrs::{Error, Result};

use super::LibraryService;
use crate::app::now;
use crate::libraries::domain::Library;
use crate::machines::Machines;
use crate::servers::Servers;
use crate::servers::application::AUTO_MACHINE;
use crate::servers::domain::Server;

const MAX_NAME: usize = 60;
/// More places than one owner has servers in practice.
pub const MAX_RUNNING: u32 = 100;
/// The form field of a server is this and its id.
pub const SERVER_FIELD: &str = "server.";
const OTHER_MACHINE: &str = "This server is not on the library's machine; choose that machine in its settings first";

/// The form as sent.
pub struct LibraryDraft {
    pub name: String,
    pub max_running: String,
    /// Empty for servers on any machine.
    pub machine: String,
    pub open_swap: bool,
    /// `server.<id>` fields, `on` for the servers in the library.
    pub fields: BTreeMap<String, String>,
}

impl LibraryDraft {
    fn servers(&self) -> Vec<String> {
        let ticked = self.fields.iter().filter(|(_, value)| value.trim() == "on");
        ticked.filter_map(|(field, _)| field.strip_prefix(SERVER_FIELD)).map(str::to_owned).collect()
    }
}

fn on_machine(server: &Server, machine_id: &str) -> bool {
    !server.auto_placed && server.machine_id.as_deref() == Some(machine_id)
}

impl LibraryService {
    /// `library` with the form applied, and the ids of its servers.
    pub(super) async fn settle(&self, library: Library, draft: LibraryDraft) -> Result<(Library, Vec<String>)> {
        let app = self.app()?;
        let mut errors: Vec<(String, String)> = Vec::new();
        let ids = draft.servers();
        let name = draft.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            errors.push(("name".into(), format!("Use 1 to {MAX_NAME} characters")));
        }
        let max_running = draft.max_running.trim().parse().ok().filter(|places| (1..=MAX_RUNNING).contains(places));
        if max_running.is_none() {
            errors.push(("maxRunning".into(), format!("Use 1 to {MAX_RUNNING}")));
        }
        let machine_id = Some(draft.machine.trim().to_owned()).filter(|id| !id.is_empty());
        if let Some(id) = &machine_id {
            let machine = app.state::<Machines>().service.get(id).await?;
            if machine.is_none_or(|machine| machine.owner_id != library.owner_id) {
                errors.push(("machine".into(), "Choose one of your machines".into()));
            }
        }
        for id in &ids {
            let field = format!("{SERVER_FIELD}{id}");
            let server = app.state::<Servers>().service.find(id).await?;
            let Some(server) = server.filter(|server| server.owner_id == library.owner_id) else {
                errors.push((field, "Choose servers of this account".into()));
                continue;
            };
            if machine_id.as_deref().is_some_and(|machine_id| !on_machine(&server, machine_id)) {
                errors.push((field, OTHER_MACHINE.into()));
            } else if self.of_server(id).await?.is_some_and(|other| other.id != library.id) {
                errors.push((field, "This server is already in another library".into()));
            }
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        let max_running = max_running.unwrap_or(1);
        Ok((Library { name, max_running, machine_id, open_swap: draft.open_swap, updated_at: now(), ..library }, ids))
    }

    /// Refuses to move a server of a library with a machine off that machine; `machine` is the choice in the
    /// server's settings form.
    pub async fn check_move(&self, server: &Server, machine: &str) -> Result<()> {
        let machine = machine.trim();
        let Some(library) = self.of_server(&server.id).await? else { return Ok(()) };
        let Some(fixed) = library.machine_id.filter(|fixed| fixed != machine || machine == AUTO_MACHINE) else {
            return Ok(());
        };
        // A machine that was removed holds nobody.
        if self.app()?.state::<Machines>().service.get(&fixed).await?.is_none() {
            return Ok(());
        }
        Err(Error::validation([(
            "machine",
            "This server's library runs on another machine; take the server out of the library first",
        )]))
    }
}
