//! Archives that become saves: unpacked beside the server's data, searched for what the game reads, and moved to
//! their place only when all of it is there.

use std::collections::BTreeMap;

use voltrs::{Error, Result};

use super::disk::ArchiveSource;
use super::level::Level;
use super::shelf::{Saves, Shelf};
use crate::app::now;
use crate::saves::domain::archive::{Found, Tree, world_name};
use crate::saves::domain::layout::{self, INCOMING};
use crate::saves::domain::{Manifest, NameRule, Origin, PartRule, short_name};
use crate::servers::application::clean_name;

/// An archive on its way in.
pub struct Import {
    pub source: ArchiveSource,
    pub label: Label,
}

/// What an import may be called.
pub struct Label {
    /// The uploaded file's name, which names the save when nothing better does.
    pub file: String,
    /// What the owner called it; empty to take the world's own name.
    pub name: String,
    pub origin: Option<Origin>,
}

impl Shelf {
    /// Whether archives can be imported for this game.
    pub fn imports(&self) -> bool {
        !self.layout.parts.is_empty() && self.rule.is_none_or(|rule| rule.archive || rule.file.is_some())
    }

    /// Turns the archive into saves, the first of them first; an archive may hold several Minecraft worlds.
    pub async fn import(&self, saves: &mut Saves, import: Import) -> Result<Vec<String>> {
        self.known()?;
        if !self.imports() {
            return Err(Error::bad_request("Saves of this game cannot be imported here; use Files."));
        }
        self.has_room(saves, 2)?;
        self.adopt(saves).await?;
        if self.rule.is_some_and(|rule| rule.file.is_some()) {
            return Ok(vec![self.import_file(import).await?]);
        }
        let incoming = format!("{INCOMING}/{}", layout::new_id());
        let uploaded = match &import.source {
            ArchiveSource::Upload(path) => Some(path.clone()),
            ArchiveSource::Remote(_) => None,
        };
        if let Err(error) = self.disk.unpack(import.source, &incoming).await {
            if let Some(path) = uploaded {
                let _ = self.disk.delete(&path).await;
            }
            return Err(error);
        }
        let sorted = self.sort(saves, &incoming, &import.label).await;
        let cleared = self.disk.delete(&incoming).await;
        let ids = sorted?;
        cleared?;
        Ok(ids)
    }

    async fn sort(&self, saves: &Saves, incoming: &str, label: &Label) -> Result<Vec<String>> {
        let tree = Tree::new(self.disk.tree(incoming).await?);
        let found = match self.rule {
            Some(rule) if rule.is_minecraft() => tree.worlds(&rule.parts),
            Some(rule) => tree.save(&rule.parts).into_iter().collect(),
            None => {
                let parts: Vec<PartRule> = self.layout.parts.iter().map(PartRule::from).collect();
                tree.save(&parts).into_iter().collect()
            }
        };
        if found.is_empty() {
            return Err(Error::bad_request(self.nothing_found()));
        }
        self.has_room(saves, found.len())?;
        let several = found.len() > 1;
        let mut ids = Vec::new();
        for (index, save) in found.into_iter().enumerate() {
            let id = layout::new_id();
            match self.place(&id, incoming, label, save, several.then_some(index + 1)).await {
                Ok(()) => ids.push(id),
                Err(error) => {
                    // The worlds before it are whole and stay.
                    let _ = self.disk.delete(&layout::folder(&id)).await;
                    return Err(error);
                }
            }
        }
        Ok(ids)
    }

    fn nothing_found(&self) -> String {
        if self.rule.is_some_and(|rule| rule.is_minecraft()) {
            return "This archive holds no Minecraft world: there is no level.dat in it.".into();
        }
        let names: Vec<&str> =
            self.layout.parts.iter().map(|part| part.path.rsplit('/').next().unwrap_or_default()).collect();
        format!("This archive holds no save of this game; it should have: {}.", names.join(", "))
    }

    async fn place(&self, id: &str, incoming: &str, label: &Label, save: Found, number: Option<usize>) -> Result<()> {
        let from = |path: &str| if path.is_empty() { incoming.to_owned() } else { format!("{incoming}/{path}") };
        let moves = save.parts.iter().map(|(part, path)| (from(path), layout::stored(id, part))).collect();
        self.disk.exchange(moves).await?;
        self.drop_kept(id).await?;
        let (world, variables) = match self.rule.and_then(|rule| rule.name.as_ref()) {
            Some(rule) => self.world_variables(id, rule, &save.name).await?,
            None => (None, BTreeMap::new()),
        };
        let level = match self.rule.is_some_and(|rule| rule.is_minecraft()) {
            true => Level::read(&self.disk, &layout::stored(id, "world")).await,
            false => None,
        };
        // "world" is what every server calls its own, so it tells nothing.
        let telling = |name: &String| !name.trim().is_empty() && !name.trim().eq_ignore_ascii_case("world");
        let own = level.and_then(|level| level.name).or(world).filter(telling).or(Some(save.name).filter(telling));
        let title = match (label.name.trim(), own) {
            (given, Some(own)) if number.is_some() && !given.is_empty() && given != own => format!("{given}: {own}"),
            (given, _) if number.is_some_and(|number| number > 1) && !given.is_empty() => {
                format!("{given} ({})", number.unwrap_or_default())
            }
            ("", own) => {
                own.unwrap_or_else(|| label.file.rsplit_once('.').map_or(&*label.file, |(stem, _)| stem).into())
            }
            (given, _) => given.to_owned(),
        };
        let manifest = Manifest {
            name: short_name(&title, "Imported"),
            created_at: now(),
            parts: self.layout.map(),
            variables,
            origin: label.origin.clone(),
            ..Manifest::default()
        };
        self.write(id, &manifest).await
    }

    /// The imported world's name and the setting that makes the game load it, or a rename when it always loads the same name.
    /// `folder` is the world's own folder, for games that keep it in one.
    async fn world_variables(
        &self,
        id: &str,
        rule: &NameRule,
        folder: &str,
    ) -> Result<(Option<String>, BTreeMap<String, String>)> {
        if let (false, Some(variable)) = (folder.is_empty(), &rule.variable) {
            return Ok((Some(folder.to_owned()), self.loads(variable, folder)?));
        }
        let Some(part) = self.layout.parts.first() else { return Ok((None, BTreeMap::new())) };
        let folder = layout::stored(id, &part.id);
        let files = self.disk.list(&folder).await?;
        let Some(world) = world_name(&rule.files, files.iter().map(|entry| entry.name.as_str())) else {
            return Ok((None, BTreeMap::new()));
        };
        if let Some(name) = rule.rename.as_ref().filter(|name| **name != world) {
            let end = rule.files.trim_start_matches('*');
            let moved = (format!("{folder}/{world}{end}"), format!("{folder}/{name}{end}"));
            self.disk.exchange(vec![moved]).await?;
        }
        let variables = match &rule.variable {
            Some(variable) => self.loads(variable, &world)?,
            None => BTreeMap::new(),
        };
        Ok((Some(world), variables))
    }

    fn loads(&self, variable: &str, world: &str) -> Result<BTreeMap<String, String>> {
        self.check_variables(&BTreeMap::from([(variable.to_owned(), world.to_owned())])).map_err(|_| {
            Error::bad_request(format!("The world is called “{world}”, which this server's settings do not accept."))
        })
    }

    /// Games whose save is one packed file take the upload as it is.
    async fn import_file(&self, import: Import) -> Result<String> {
        let (Some(rule), Some(part)) = (self.rule.and_then(|rule| rule.file.as_ref()), self.layout.parts.first())
        else {
            return Err(Error::bad_request(self.nothing_found()));
        };
        let ArchiveSource::Upload(path) = import.source else {
            return Err(Error::bad_request("Saves of this game cannot be imported here; use Files."));
        };
        let file = clean_name("file", &import.label.file)?;
        let world = file.rsplit_once('.').filter(|(_, end)| end.eq_ignore_ascii_case(&rule.extension));
        let Some((world, _)) = world else {
            return Err(Error::bad_request(format!("Choose the game's own .{} save.", rule.extension)));
        };
        let variables = self.loads(&rule.variable, world)?;
        let id = layout::new_id();
        let target = format!("{}/{world}.{}", layout::stored(&id, &part.id), rule.extension);
        self.disk.exchange(vec![(path, target)]).await?;
        let title = if import.label.name.trim().is_empty() { world } else { &import.label.name };
        let manifest = Manifest {
            name: short_name(title, "Imported"),
            created_at: now(),
            parts: self.layout.map(),
            variables,
            ..Manifest::default()
        };
        self.write(&id, &manifest).await?;
        Ok(id)
    }
}
