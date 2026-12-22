//! The saves of one server as they are on its machine: which one is in play, the stored ones, and small changes to
//! them. Everything is read from the files, so saves travel with the server, its backups and its moves.

use std::collections::BTreeMap;
use std::sync::Arc;

use demand_eggs::Egg;
use demand_protocol::v1::FileKind;
use serde::{Deserialize, Serialize};
use tokio::task::JoinSet;
use voltrs::{Error, Result};

use super::disk::Disk;
use crate::app::now;
use crate::machines::application::MachineService;
use crate::saves::domain::layout::{self, CHOICE, SAVES};
use crate::saves::domain::{GameRule, LEVEL_NAME, Layout, MAX_SAVES, Manifest, Part, short_name};
use crate::servers::application::ServerService;
use crate::servers::domain::Server;

/// What asks for the save in play, whatever its id; it has none until something is changed.
pub const CURRENT: &str = "current";
const DEFAULT_LEVEL: &str = "world";
const NO_SUCH_SAVE: &str = "This save is not on the server any more.";

/// The folders an owner chose, as `.demand/saves.json` keeps them.
#[derive(Default, Serialize, Deserialize)]
struct Choice {
    folders: Vec<String>,
}

pub struct Shelf {
    pub disk: Disk,
    pub server: Server,
    pub egg: Egg,
    /// `None` for a game Demand does not know.
    pub rule: Option<&'static GameRule>,
    /// Without parts until the owner chose the folders of an unknown game.
    pub layout: Layout,
    /// Egg variables, and the world folder of Minecraft Java.
    pub values: BTreeMap<String, String>,
}

/// The saves found on the machine.
#[derive(Clone, Default)]
pub struct Saves {
    /// The save in play; `None` until the first change gives it an id.
    pub active: Option<String>,
    pub all: BTreeMap<String, Manifest>,
}

impl Saves {
    /// The id behind `save`, which may say `current`; `None` for a current save without an id.
    pub fn id(&self, save: &str) -> Result<Option<String>> {
        if save == CURRENT || self.active.as_deref() == Some(save) {
            return Ok(self.active.clone());
        }
        self.all.contains_key(save).then(|| Some(save.to_owned())).ok_or_else(|| Error::bad_request(NO_SUCH_SAVE))
    }

    /// A save that is not in play.
    pub fn stored(&self, save: &str) -> Result<(String, Manifest)> {
        let id = self.id(save)?.filter(|id| self.active.as_ref() != Some(id));
        let id = id.ok_or_else(|| Error::bad_request("This save is in play. Switch to another one first."))?;
        let manifest = self.all.get(&id).cloned().unwrap_or_default();
        Ok((id, manifest))
    }
}

impl Shelf {
    pub async fn open(
        server: Server,
        egg: Option<Egg>,
        servers: &ServerService,
        machines: &Arc<MachineService>,
    ) -> Result<Self> {
        let disk = Disk::of(&server, machines)?;
        let egg = egg.ok_or_else(|| Error::bad_request("The egg of this server is no longer in the catalogue."))?;
        let rule = GameRule::of(&egg);
        let mut values: BTreeMap<String, String> =
            server.variables.iter().map(|item| (item.env.clone(), item.value.clone())).collect();
        let layout = match rule {
            Some(rule) => {
                if rule.reads_level_name() {
                    let file = servers.read_properties(&server, machines).await?;
                    let name = file.entries.into_iter().find(|(key, _)| key == LEVEL_NAME).map(|(_, name)| name);
                    let name = name.filter(|name| !name.trim().is_empty()).unwrap_or_else(|| DEFAULT_LEVEL.into());
                    values.insert(LEVEL_NAME.into(), name);
                }
                rule.layout(&values).ok_or_else(|| {
                    Error::bad_request(
                        "The world's name in the settings does not work as a folder name; change it first.",
                    )
                })?
            }
            None => chosen(&disk).await?,
        };
        Ok(Self { disk, server, egg, rule, layout, values })
    }

    /// What is on the machine now.
    pub async fn saves(&self) -> Result<Saves> {
        let mut saves = Saves::default();
        let mut reads = JoinSet::new();
        for entry in self.disk.list(SAVES).await? {
            if let Some(id) = layout::marked(&entry.name) {
                saves.active = Some(id.to_owned());
            } else if entry.kind() == FileKind::Folder && layout::is_id(&entry.name) {
                let disk = self.disk.clone();
                reads.spawn(async move {
                    let manifest = disk.read(&layout::manifest(&entry.name)).await?;
                    // A save cut off before its manifest was written still holds files, so it is shown.
                    let manifest = manifest.and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
                    Ok::<_, Error>((entry.name, manifest))
                });
            }
        }
        while let Some(read) = reads.join_next().await {
            let (id, manifest) = read.map_err(|error| Error::internal(error.to_string()))??;
            saves.all.insert(id, manifest);
        }
        // A marker without its folder names nothing.
        saves.active = saves.active.filter(|id| saves.all.contains_key(id));
        Ok(saves)
    }

    pub async fn write(&self, id: &str, manifest: &Manifest) -> Result<()> {
        let text = serde_json::to_vec_pretty(manifest).map_err(|error| Error::internal(error.to_string()))?;
        self.disk.write(&layout::manifest(id), text).await
    }

    /// Gives the save in play an id, so other saves can stand beside it.
    pub async fn adopt(&self, saves: &mut Saves) -> Result<String> {
        if let Some(id) = &saves.active {
            return Ok(id.clone());
        }
        let id = layout::new_id();
        let manifest = Manifest { name: self.default_name(), created_at: now(), ..Manifest::default() };
        self.write(&id, &manifest).await?;
        self.disk.write(&layout::marker(&id), Vec::new()).await?;
        saves.active = Some(id.clone());
        saves.all.insert(id.clone(), manifest);
        Ok(id)
    }

    /// What the save in play is called before anyone names it: as the game calls it, else like the server.
    pub fn default_name(&self) -> String {
        let named = self.rule.and_then(|rule| {
            let variable = rule.name.as_ref().and_then(|name| name.variable.as_ref());
            let variable = variable.or(rule.file.as_ref().map(|file| &file.variable));
            variable.or_else(|| rule.is_java().then_some(&*LEVEL)).cloned()
        });
        let named = named.and_then(|name| self.values.get(&name)).filter(|name| !name.trim().is_empty());
        short_name(named.unwrap_or(&self.server.name), "Save")
    }

    /// The values the save in play was made with.
    pub fn save_variables(&self) -> BTreeMap<String, String> {
        let wanted = self.rule.map(|rule| rule.variables.as_slice()).unwrap_or_default();
        wanted.iter().filter_map(|env| Some((env.clone(), self.values.get(env)?.clone()))).collect()
    }

    pub fn has_room(&self, saves: &Saves, more: usize) -> Result<()> {
        if saves.all.len() + more > MAX_SAVES {
            return Err(Error::bad_request(format!("A server keeps up to {MAX_SAVES} saves; delete one first.")));
        }
        Ok(())
    }

    /// Refused until Demand knows what to store.
    pub fn known(&self) -> Result<()> {
        if self.layout.parts.is_empty() {
            return Err(Error::bad_request("Choose the folders that hold the save first."));
        }
        Ok(())
    }

    /// Checks values for the variables that belong to a save against the egg's rules.
    pub fn check_variables(&self, values: &BTreeMap<String, String>) -> Result<BTreeMap<String, String>> {
        let own = self.rule.map(|rule| rule.variables.as_slice()).unwrap_or_default();
        let mut errors = Vec::new();
        let mut checked = BTreeMap::new();
        for variable in self.egg.variables.iter().filter(|variable| own.contains(&variable.env)) {
            let Some(value) = values.get(&variable.env).map(|value| value.trim()) else { continue };
            if let Err(failure) = variable.check(value) {
                errors.push((format!("var.{}", variable.env), format!("{} {failure}", variable.name)));
            }
            checked.insert(variable.env.clone(), value.to_owned());
        }
        if errors.is_empty() { Ok(checked) } else { Err(Error::validation(errors)) }
    }
}

static LEVEL: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| LEVEL_NAME.to_owned());

/// The folders the owner chose, as a layout. A part's id is its path, so a changed choice never mixes folders.
async fn chosen(disk: &Disk) -> Result<Layout> {
    let choice = disk.read(CHOICE).await?.and_then(|bytes| serde_json::from_slice::<Choice>(&bytes).ok());
    let folders = choice.unwrap_or_default().folders;
    Ok(Layout {
        parts: folders.into_iter().map(|path| Part { id: path.replace('/', "~"), path }).collect(),
        keep: Vec::new(),
    })
}

pub async fn choose(disk: &Disk, folders: Vec<String>) -> Result<()> {
    let text = serde_json::to_vec_pretty(&Choice { folders }).map_err(|error| Error::internal(error.to_string()))?;
    disk.write(CHOICE, text).await
}
