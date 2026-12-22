//! One save out of play and another into it, by renames on the machine that all happen or none.

use std::collections::{BTreeMap, BTreeSet};

use voltrs::{Error, Result, log};

use super::shelf::{Saves, Shelf};
use crate::app::now;
use crate::saves::domain::layout::{self, Layout};
use crate::saves::domain::{Manifest, short_name};
use crate::servers::application::{PropertiesChanges, ServerService, variable_field};

const SEED: &str = "level-seed";

impl Shelf {
    /// Puts the stored save `id` in play. The server must be stopped and stay stopped meanwhile.
    pub async fn exchange(&self, servers: &ServerService, saves: &mut Saves, id: &str) -> Result<()> {
        self.known()?;
        let (id, target) = saves.stored(id)?;
        let from = self.adopt(saves).await?;
        let leaving = saves.all.get(&from).cloned().unwrap_or_default();

        let variables = self.check_variables(&target.variables)?;
        let changed = variables.iter().any(|(env, value)| self.values.get(env) != Some(value));
        let next = self.layout_with(&variables)?.with_stored(&target.parts);
        self.nothing_in_the_way(&next).await?;
        let has_files = !self.disk.list(&layout::data(&id)).await?.is_empty();

        let stored =
            Manifest { stored_at: now(), parts: self.layout.map(), variables: self.save_variables(), ..leaving };
        self.write(&from, &stored).await?;
        if !has_files {
            // Before the exchange, so a failure changes nothing; a world that exists does not read its seed again.
            self.set_seed(servers, &target.seed).await?;
        }
        if changed {
            self.set_variables(servers, &variables).await?;
        }
        if let Err(error) = self.disk.exchange(self.layout.exchange(&from, &id, &next)).await {
            if changed && let Err(undone) = self.set_variables(servers, &self.save_variables()).await {
                log::error(&format!("server {}: variables not set back: {}", self.server.id, undone.message()));
            }
            return Err(error);
        }
        saves.active = Some(id.clone());
        self.tidy(&layout::data(&id)).await;
        self.tidy(layout::KEPT).await;
        if !has_files && self.rule.is_some_and(|rule| rule.folder) {
            for part in &next.parts {
                self.disk.make_folder(&part.path).await?;
            }
        }
        Ok(())
    }

    /// The live paths once `variables` are set.
    fn layout_with(&self, variables: &BTreeMap<String, String>) -> Result<Layout> {
        let Some(rule) = self.rule else { return Ok(self.layout.clone()) };
        let mut values = self.values.clone();
        values.extend(variables.clone());
        rule.layout(&values)
            .ok_or_else(|| Error::bad_request("The save's settings do not fit this server's game any more."))
    }

    /// Refuses to mix a save with files that belong to neither of the two.
    async fn nothing_in_the_way(&self, next: &Layout) -> Result<()> {
        let live = self.layout.paths();
        let new: Vec<String> = next.paths().into_iter().filter(|path| !live.contains(path)).collect();
        if new.is_empty() {
            return Ok(());
        }
        match self.disk.measure(new).await?.into_keys().next() {
            Some(path) => Err(Error::bad_request(format!(
                "“{path}” is already on the server and belongs to no save; rename or delete it in Files first."
            ))),
            None => Ok(()),
        }
    }

    async fn set_variables(&self, servers: &ServerService, variables: &BTreeMap<String, String>) -> Result<()> {
        let mut fields: BTreeMap<String, String> =
            self.server.variables.iter().map(|item| (variable_field(&item.env), item.value.clone())).collect();
        fields.extend(variables.iter().map(|(env, value)| (variable_field(env), value.clone())));
        servers.update_variables(self.server.clone(), Some(&self.egg), &fields).await.map(|_| ())
    }

    /// Deletes a folder nothing is left in.
    async fn tidy(&self, path: &str) {
        if self.disk.list(path).await.is_ok_and(|entries| entries.is_empty()) {
            let _ = self.disk.delete(path).await;
        }
    }

    /// The seed of a world the game will make; without this it would repeat the one before it.
    async fn set_seed(&self, servers: &ServerService, seed: &str) -> Result<()> {
        if !self.rule.is_some_and(|rule| rule.seed) {
            return Ok(());
        }
        let machines = &self.disk.machines;
        let file = servers.read_properties(&self.server, machines).await?;
        let now = file.entries.iter().find(|(key, _)| key == SEED).map_or("", |(_, value)| value);
        if now == seed {
            return Ok(());
        }
        let changes = PropertiesChanges {
            hash: file.hash,
            changes: BTreeMap::from([(SEED.to_owned(), seed.to_owned())]),
            removed: BTreeSet::new(),
            icon: None,
        };
        servers.save_properties(&self.server, machines, changes).await
    }

    /// Finishes an exchange the machine lost its power in: files of the save in play that are still stored go to
    /// their place. When something new took that place, they become a save of their own.
    pub async fn repair(&self, saves: &mut Saves) -> Result<()> {
        let Some(id) = saves.active.clone() else { return Ok(()) };
        if self.disk.list(&layout::data(&id)).await?.is_empty() && self.disk.list(layout::KEPT).await?.is_empty() {
            return Ok(());
        }
        let manifest = saves.all.get(&id).cloned().unwrap_or_default();
        let next = self.layout.with_stored(&manifest.parts);
        if self.disk.exchange(next.back(&id)).await.is_ok() {
            log::info(&format!("server {}: an interrupted change of saves was finished", self.server.id));
        } else {
            let own = layout::new_id();
            let name =
                format!("{} (recovered)", short_name(&manifest.name, "Save").chars().take(45).collect::<String>());
            let recovered = Manifest { name, stored_at: now(), created_at: now(), ..manifest };
            self.write(&own, &recovered).await?;
            self.disk.exchange(vec![(layout::data(&id), layout::data(&own))]).await?;
            // Either the server's own files are back already, or it wrote new ones.
            if self.disk.exchange(next.back(&id)).await.is_err() {
                self.disk.delete(layout::KEPT).await?;
            }
            saves.all.insert(own, recovered);
        }
        self.tidy(&layout::data(&id)).await;
        self.tidy(layout::KEPT).await;
        Ok(())
    }
}
