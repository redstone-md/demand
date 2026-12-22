//! Where a save's files are, live and stored, and the moves that exchange two saves.

use std::collections::BTreeMap;

/// Stored saves, one folder each, named by the save's id.
pub const SAVES: &str = ".demand/saves";
/// Uploads still arriving.
pub const UPLOADS: &str = ".demand/uploads";
/// Archives unpacked but not yet sorted into a save.
pub const INCOMING: &str = ".demand/incoming";
/// The folders the owner chose for a game Demand does not know.
pub const CHOICE: &str = ".demand/saves.json";
/// Server settings taken out of a save's folder while saves are exchanged.
pub const KEPT: &str = ".demand/kept";
/// The empty file `active.<id>` names the save in play. Its rename is a step of the exchange, so which save is
/// active and where the files are change together.
const ACTIVE: &str = "active.";

/// A file or folder of the save, live at `path` and stored under `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub id: String,
    pub path: String,
}

/// The live paths of a server's save.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Layout {
    pub parts: Vec<Part>,
    /// Files inside the parts that belong to the server, not to the save.
    pub keep: Vec<String>,
}

pub type Move = (String, String);

pub fn folder(save: &str) -> String {
    format!("{SAVES}/{save}")
}

pub fn manifest(save: &str) -> String {
    format!("{SAVES}/{save}/save.json")
}

/// The files of a stored save.
pub fn data(save: &str) -> String {
    format!("{SAVES}/{save}/data")
}

pub fn stored(save: &str, part: &str) -> String {
    format!("{SAVES}/{save}/data/{part}")
}

pub fn marker(save: &str) -> String {
    format!("{SAVES}/{ACTIVE}{save}")
}

/// The save a marker file names.
pub fn marked(name: &str) -> Option<&str> {
    name.strip_prefix(ACTIVE).filter(|id| is_id(id))
}

/// Ids are UUIDs without dashes, so none is a path or a marker.
pub fn is_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| byte.is_ascii_hexdigit())
}

pub fn new_id() -> String {
    uuid::Uuid::now_v7().simple().to_string()
}

impl Layout {
    pub fn paths(&self) -> Vec<String> {
        self.parts.iter().map(|part| part.path.clone()).collect()
    }

    /// Part id to live path, as a stored save remembers it.
    pub fn map(&self) -> BTreeMap<String, String> {
        self.parts.iter().map(|part| (part.id.clone(), part.path.clone())).collect()
    }

    /// Where the parts of a stored save go: to the paths the server uses now, and a part the server does not have
    /// any more back to where it was.
    pub fn with_stored(&self, remembered: &BTreeMap<String, String>) -> Self {
        let mut layout = self.clone();
        for (id, path) in remembered {
            if !layout.parts.iter().any(|part| &part.id == id || &part.path == path) {
                layout.parts.push(Part { id: id.clone(), path: path.clone() });
            }
        }
        layout
    }

    /// The steps that store the live save `from` and put `to` in its place, for `MovePaths` with `skip_missing`.
    pub fn exchange(&self, from: &str, to: &str, next: &Self) -> Vec<Move> {
        let kept = |index: usize| format!("{KEPT}/{index}");
        let mut moves: Vec<Move> = Vec::new();
        moves.extend(self.keep.iter().enumerate().map(|(index, path)| (path.clone(), kept(index))));
        moves.extend(self.parts.iter().map(|part| (part.path.clone(), stored(from, &part.id))));
        moves.push((marker(from), marker(to)));
        moves.extend(next.back(to));
        moves
    }

    /// The steps that put what is left of the active save `id` in its place: its stored parts and the server's own
    /// files.
    pub fn back(&self, id: &str) -> Vec<Move> {
        let parts = self.parts.iter().map(|part| (stored(id, &part.id), part.path.clone()));
        let keep = self.keep.iter().enumerate().map(|(index, path)| (format!("{KEPT}/{index}"), path.clone()));
        parts.chain(keep).collect()
    }

    /// The server's own files as they are in a copy of the save under `id`, which must not hold them.
    pub fn kept_in(&self, id: &str) -> Vec<String> {
        let inside = |path: &String| {
            self.parts.iter().find_map(|part| {
                let rest = path.strip_prefix(&part.path)?.strip_prefix('/')?;
                Some(format!("{}/{rest}", stored(id, &part.id)))
            })
        };
        self.keep.iter().filter_map(inside).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(path: &str) -> Layout {
        let part = |id: &str, path: String| Part { id: id.into(), path };
        Layout {
            parts: vec![part("world", path.into()), part("nether", format!("{path}_nether"))],
            keep: vec![format!("{path}/cfg")],
        }
    }

    #[test]
    fn an_exchange_stores_one_save_and_its_marker_before_the_other_takes_its_place() {
        let moves = layout("world").exchange("a", "b", &layout("world"));
        let expected = [
            ("world/cfg", ".demand/kept/0"),
            ("world", ".demand/saves/a/data/world"),
            ("world_nether", ".demand/saves/a/data/nether"),
            (".demand/saves/active.a", ".demand/saves/active.b"),
            (".demand/saves/b/data/world", "world"),
            (".demand/saves/b/data/nether", "world_nether"),
            (".demand/kept/0", "world/cfg"),
        ];
        assert_eq!(moves, expected.map(|(from, to)| (from.to_owned(), to.to_owned())));
        assert_eq!(layout("world").kept_in("b"), [".demand/saves/b/data/world/cfg"]);
    }

    #[test]
    fn a_part_the_server_lost_goes_back_to_where_it_was() {
        let remembered = BTreeMap::from([("world".into(), "old".into()), ("mods".into(), "mods-data".into())]);
        let next = layout("new").with_stored(&remembered);
        assert_eq!(next.map()["world"], "new");
        assert_eq!(next.map()["mods"], "mods-data");
    }
}
