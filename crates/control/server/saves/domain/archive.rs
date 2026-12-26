//! Finding the parts of a save in an unpacked archive, however its author packed them.

use super::games::PartRule;

/// Worlds of one archive that become saves; an archive with more is a collection to be picked from by hand.
pub const MAX_WORLDS: usize = 10;

/// A file or folder of the archive.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Relative to the archive's root, joined with `/`.
    pub path: String,
    pub folder: bool,
}

/// One save of an archive.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The world's folder name; empty when it is the archive's root or the world has no folder.
    pub name: String,
    /// Part id and its path in the archive; an empty path is the root itself.
    pub parts: Vec<(String, String)>,
}

/// The items of an archive, the nearest to its root first.
pub struct Tree(Vec<Item>);

impl Tree {
    pub fn new(mut items: Vec<Item>) -> Self {
        items.sort_by_cached_key(|item| (item.path.matches('/').count(), item.path.clone()));
        Self(items)
    }

    /// Every Minecraft world: a folder with a `level.dat`, together with the Nether and the End that Bukkit
    /// servers keep in folders beside it.
    pub fn worlds(&self, parts: &[PartRule]) -> Vec<Found> {
        let holds = |item: &&Item| !item.folder && name(&item.path) == "level.dat";
        let mut folders: Vec<&str> = Vec::new();
        for folder in self.0.iter().filter(holds).map(|item| parent(&item.path)) {
            // A copy kept inside a world, such as a backup, is part of that world.
            if !folders.iter().any(|outer| outer.is_empty() || folder.starts_with(&format!("{outer}/"))) {
                folders.push(folder);
            }
        }
        let beside = |id: &str| if id == "nether" { "_nether" } else { "_the_end" };
        let extra = |folder: &str| {
            let base = folder.strip_suffix("_nether").or_else(|| folder.strip_suffix("_the_end"));
            base.is_some_and(|base| folders.contains(&base))
        };
        let worlds = folders.iter().filter(|folder| !extra(folder)).map(|folder| {
            let mut found = Found { name: name(folder).to_owned(), parts: vec![("world".into(), (*folder).into())] };
            for part in parts.iter().skip(1) {
                let path = format!("{folder}{}", beside(&part.id));
                if !folder.is_empty() && self.0.iter().any(|item| item.folder && item.path == path) {
                    found.parts.push((part.id.clone(), path));
                }
            }
            found
        });
        worlds.take(MAX_WORLDS).collect()
    }

    /// The one save of another game; `None` when the archive has nothing like it.
    pub fn save(&self, parts: &[PartRule]) -> Option<Found> {
        let mut found = Found::default();
        for part in parts {
            let path = match &part.holds {
                Some(file) => self.holder(file).map(str::to_owned).or_else(|| {
                    let world =
                        part.inside.as_ref().and_then(|file| self.holder(file)).filter(|world| !world.is_empty())?;
                    name(world).clone_into(&mut found.name);
                    Some(parent(world).to_owned())
                }),
                None => self.ending(part.tail.as_deref().unwrap_or_else(|| name(&part.path))),
            };
            found.parts.extend(path.map(|path| (part.id.clone(), path)));
        }
        if let ([only], true) = (parts, found.parts.is_empty())
            && only.holds.is_none()
        {
            found.parts.push((only.id.clone(), self.root()));
        }
        // Parts inside each other cannot both be moved.
        let nested = |a: &str, b: &str| a != b && (a.is_empty() || b.starts_with(&format!("{a}/")));
        let clash = found.parts.iter().any(|(_, a)| found.parts.iter().any(|(_, b)| nested(a, b)));
        (!found.parts.is_empty() && !clash).then_some(found)
    }

    /// The nearest folder with a file like `pattern`.
    fn holder(&self, pattern: &str) -> Option<&str> {
        let file = self.0.iter().find(|item| !item.folder && matches(pattern, name(&item.path)))?;
        Some(parent(&file.path))
    }

    /// The nearest item whose path ends in `tail`.
    fn ending(&self, tail: &str) -> Option<String> {
        let tail = format!("/{}", tail.to_lowercase());
        let found = self.0.iter().find(|item| format!("/{}", item.path.to_lowercase()).ends_with(&tail))?;
        Some(found.path.clone())
    }

    /// The archive's content without the single folders wrapped around it.
    fn root(&self) -> String {
        let mut root = String::new();
        loop {
            let mut inside = self.0.iter().filter(|item| parent(&item.path) == root && !item.path.is_empty());
            match (inside.next(), inside.next()) {
                (Some(only), None) if only.folder => root = only.path.clone(),
                _ => return root,
            }
        }
    }
}

/// Whether the file `name` is `pattern`: `*.ext` or a whole name.
pub fn matches(pattern: &str, name: &str) -> bool {
    let (name, pattern) = (name.to_lowercase(), pattern.to_lowercase());
    match pattern.strip_prefix('*') {
        Some(end) => name.len() > end.len() && name.ends_with(&end),
        None => name == pattern,
    }
}

/// The world a game would load among `files`, without the ending of `pattern`; automatic backups come last.
pub fn world_name<'a>(pattern: &str, files: impl Iterator<Item = &'a str>) -> Option<String> {
    let end = pattern.trim_start_matches('*').len();
    let mut names: Vec<&str> =
        files.filter(|file| matches(pattern, file)).filter_map(|file| file.get(..file.len() - end)).collect();
    names.sort_by_key(|name| (name.to_lowercase().contains("backup"), name.len()));
    names.first().map(|name| (*name).to_owned())
}

fn name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(parent, _)| parent)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(files: &[&str]) -> Tree {
        let mut items: Vec<Item> = Vec::new();
        for file in files {
            for (index, _) in file.match_indices('/') {
                let path = file[..index].to_owned();
                if !items.iter().any(|item| item.path == path) {
                    items.push(Item { path, folder: true });
                }
            }
            items.push(Item { path: (*file).into(), folder: false });
        }
        Tree::new(items)
    }

    fn part(id: &str, holds: Option<&str>, tail: Option<&str>) -> PartRule {
        let (holds, tail) = (holds.map(Into::into), tail.map(Into::into));
        PartRule { id: id.into(), path: format!("data/{id}"), holds, inside: None, tail }
    }

    fn found(name: &str, parts: &[(&str, &str)]) -> Found {
        Found { name: name.into(), parts: parts.iter().map(|(id, path)| ((*id).into(), (*path).into())).collect() }
    }

    #[test]
    fn worlds_are_found_at_the_root_deep_down_and_beside_each_other() {
        let parts = [part("world", None, None), part("nether", None, None), part("end", None, None)];
        assert_eq!(tree(&["level.dat", "region/r.mca"]).worlds(&parts), [found("", &[("world", "")])]);
        let paper = tree(&["s/w/level.dat", "s/w/backup/level.dat", "s/w_nether/level.dat", "s/w_the_end/DIM1/x"]);
        let expected = found("w", &[("world", "s/w"), ("nether", "s/w_nether"), ("end", "s/w_the_end")]);
        assert_eq!(paper.worlds(&parts), [expected]);
        let two = tree(&["readme.txt", "maps/a/level.dat", "maps/b/level.dat"]);
        assert_eq!(two.worlds(&parts), [found("a", &[("world", "maps/a")]), found("b", &[("world", "maps/b")])]);
        assert!(tree(&["pack.mcmeta"]).worlds(&parts).is_empty());
    }

    #[test]
    fn other_saves_are_found_by_a_file_a_folder_or_the_only_content() {
        let valheim = [part("worlds", Some("*.fwl"), None)];
        assert_eq!(tree(&["x/y/W.fwl", "x/y/W.db"]).save(&valheim), Some(found("", &[("worlds", "x/y")])));
        assert_eq!(tree(&["x/readme"]).save(&valheim), None);
        let valheim = [PartRule { inside: Some("*.fwl2".into()), ..valheim[0].clone() }];
        assert_eq!(tree(&["x/W/_main.1.fwl2"]).save(&valheim), Some(found("W", &[("worlds", "x")])));
        assert_eq!(tree(&["W/_main.1.fwl2"]).save(&valheim), Some(found("W", &[("worlds", "")])));
        assert_eq!(tree(&["_main.1.fwl2"]).save(&valheim), None);
        let dst = [part("master", None, Some("Master/save")), part("caves", None, Some("Caves/save"))];
        let cluster = tree(&["Cluster_1/Master/save/a", "Cluster_1/Caves/save/b", "Cluster_1/cluster.ini"]);
        let expected = found("", &[("master", "Cluster_1/Master/save"), ("caves", "Cluster_1/Caves/save")]);
        assert_eq!(cluster.save(&dst), Some(expected));
        assert_eq!(tree(&["a", "b"]).save(&dst), None);
        let one = [part("saves", None, None)];
        assert_eq!(tree(&["x/one.sav", "x/two.sav"]).save(&one), Some(found("", &[("saves", "x")])));
    }

    #[test]
    fn the_world_to_load_is_not_a_backup() {
        let files = ["W_backup_auto-1.fwl", "World.fwl", "World.db"];
        assert_eq!(world_name("*.fwl", files.into_iter()).as_deref(), Some("World"));
        assert_eq!(world_name("*.wld", files.into_iter()), None);
    }
}
