//! Small changes to the saves of a server: create, rename, copy, delete, and the choice of folders.

use std::collections::BTreeMap;

use voltrs::{Error, Result};

use super::shelf::{Saves, Shelf, choose};
use crate::app::now;
use crate::saves::domain::layout::{self, SAVES};
use crate::saves::domain::{Manifest, clean_name, short_name};
use crate::servers::application::clean_path;

/// Folders an owner may choose for one save.
const MAX_FOLDERS: usize = 10;
const MAX_SEED: usize = 100;

/// A save the game will generate the first time it is played.
pub struct NewSave {
    pub name: String,
    pub seed: String,
    pub variables: BTreeMap<String, String>,
}

impl Shelf {
    /// A save without files: the game makes its world once it is switched to.
    pub async fn create(&self, saves: &mut Saves, new: NewSave) -> Result<String> {
        self.known()?;
        if self.rule.is_some_and(|rule| !rule.fresh) {
            return Err(Error::bad_request("This game does not start without a world; import one instead."));
        }
        let name = clean_name(&new.name)?;
        let seed = new.seed.trim().to_owned();
        if seed.chars().count() > MAX_SEED || seed.chars().any(char::is_control) {
            return Err(Error::validation([("seed", format!("Use up to {MAX_SEED} characters"))]));
        }
        let variables = self.check_variables(&new.variables)?;
        self.has_room(saves, 2)?;
        self.adopt(saves).await?;
        let id = layout::new_id();
        self.write(&id, &Manifest { name, created_at: now(), variables, seed, ..Manifest::default() }).await?;
        Ok(id)
    }

    pub async fn rename(&self, saves: &mut Saves, save: &str, name: &str) -> Result<()> {
        let name = clean_name(name)?;
        let id = match saves.id(save)? {
            Some(id) => id,
            None => self.adopt(saves).await?,
        };
        let manifest = Manifest { name, ..saves.all.get(&id).cloned().unwrap_or_default() };
        self.write(&id, &manifest).await
    }

    pub async fn delete(&self, saves: &Saves, save: &str) -> Result<()> {
        let (id, _) = saves.stored(save)?;
        self.disk.delete(&layout::folder(&id)).await
    }

    /// Copies a save; the one in play must not be running.
    pub async fn duplicate(&self, saves: &mut Saves, save: &str) -> Result<String> {
        self.known()?;
        self.has_room(saves, 2)?;
        let source = match saves.id(save)? {
            Some(id) => id,
            None => self.adopt(saves).await?,
        };
        let from = saves.all.get(&source).cloned().unwrap_or_default();
        let live = saves.active.as_deref() == Some(&source);
        let id = layout::new_id();
        let copied = self.copy_files(&source, &id, live).await;
        let manifest = Manifest {
            name: format!("{} (2)", short_name(&from.name, "Save").chars().take(55).collect::<String>()),
            created_at: now(),
            variables: if live { self.save_variables() } else { from.variables },
            parts: if live { self.layout.map() } else { from.parts },
            ..from
        };
        let finished = match copied {
            Ok(()) => self.write(&id, &manifest).await,
            Err(error) => Err(error),
        };
        if let Err(error) = finished {
            // Half a copy is no save.
            let _ = self.disk.delete(&layout::folder(&id)).await;
            return Err(error);
        }
        Ok(id)
    }

    async fn copy_files(&self, source: &str, id: &str, live: bool) -> Result<()> {
        if !live {
            let data = layout::data(source);
            if self.disk.measure(vec![data.clone()]).await?.is_empty() {
                return Ok(());
            }
            return self.disk.copy(&data, &layout::data(id)).await;
        }
        let there = self.disk.measure(self.layout.paths()).await?;
        for part in self.layout.parts.iter().filter(|part| there.contains_key(&part.path)) {
            self.disk.copy(&part.path, &layout::stored(id, &part.id)).await?;
        }
        self.drop_kept(id).await
    }

    /// Takes the server's own files out of a copied or imported save.
    pub async fn drop_kept(&self, id: &str) -> Result<()> {
        for path in self.layout.kept_in(id) {
            self.disk.delete(&path).await?;
        }
        Ok(())
    }

    /// Remembers which folders hold the save of a game Demand does not know.
    pub async fn choose(&self, saves: &Saves, folders: &[String]) -> Result<()> {
        if self.rule.is_some() {
            return Err(Error::bad_request("Demand knows where this game keeps its saves."));
        }
        if saves.all.keys().any(|id| saves.active.as_ref() != Some(id)) {
            return Err(Error::bad_request("Delete the stored saves first: they hold the folders chosen before."));
        }
        let mut chosen: Vec<String> = Vec::new();
        for folder in folders {
            let folder = clean_path(folder)?;
            let own = folder.is_empty() || folder == ".demand" || folder.starts_with(".demand/");
            let nested = |other: &String| {
                *other == folder || other.starts_with(&format!("{folder}/")) || folder.starts_with(&format!("{other}/"))
            };
            if own || chosen.iter().any(nested) {
                return Err(Error::bad_request("Choose folders of the game that are not inside each other."));
            }
            chosen.push(folder);
        }
        if chosen.is_empty() || chosen.len() > MAX_FOLDERS {
            return Err(Error::bad_request(format!("Choose 1 to {MAX_FOLDERS} folders.")));
        }
        choose(&self.disk, chosen).await?;
        // The save in play is what the new folders hold; its old description says nothing about them.
        if saves.active.is_some() { self.disk.delete(SAVES).await } else { Ok(()) }
    }
}
