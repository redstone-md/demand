//! Starting a server again without the mods that broke its start. A pack often brings mods made only for the
//! player's game, and nothing says so reliably before they crash a server.

use std::collections::BTreeSet;
use std::io::Read;
use std::path::Path;

use cap_std::fs::Dir;
use demand_protocol::v1::{ServerPhase, ServerSpec};
use flate2::read::GzDecoder;

use super::browse::explain;
use super::culprits::named;
use super::docker::{Ending, Exit};
use super::packs::{Mod, blocking, contents, download, sides};
use super::trees::site::Site;
use super::{Supervisor, lock};
use crate::session::log;

/// A loader mostly names every broken mod at once, but some only show when others are gone.
const ROUNDS: u32 = 10;
const MODS: &str = "mods";
const JAR: &str = ".jar";
/// What the panel also appends to a mod the owner switched off; an update of the pack keeps it off.
const OFF: &str = ".disabled";
const PROPERTIES: &str = "server.properties";
/// The name of a string tag in `level.dat`, where Forge and NeoForge list the mods a world was played with.
const LISTED: &[u8] = b"\x08\x00\x05ModId";
const MAX_LEVEL: u64 = 256 << 20;

/// A start under way, with what another one needs.
pub(super) struct Started {
    pub spec: ServerSpec,
    /// The console before it.
    pub mark: u64,
    pub round: u32,
}

impl Supervisor {
    /// Switches off what broke `started` and starts the server again; `false` when that is not the way out.
    pub(super) async fn mend(&self, started: Started, exit: &Exit, ending: &Ending) -> bool {
        let Started { spec, mark, round } = started;
        let broken = named(&lock(&self.inner.output).since(&spec.id, mark));
        let Ok(data) = self.data(&spec.id) else { return false };
        if ending.oom_killed || round >= ROUNDS || broken.is_empty() {
            return false;
        }
        let off = match blocking(move || switch_off(&download::open(&data)?, &broken)).await {
            Ok(off) if !off.is_empty() => off,
            Ok(_) => return false,
            Err(error) => {
                log(&format!("server {}: its broken mods stay on: {error}", spec.id));
                return false;
            }
        };
        // The crash is worth keeping: it says why these mods are off.
        self.ended(&spec.id, exit, ending);
        self.tell_list(&spec.id, "Switched off, they broke the start; starting again without them", &off);
        if self.halted(&spec.id) {
            return true;
        }
        let id = spec.id.clone();
        if let Err(error) = self.boot(spec, round + 1).await {
            self.start_failed(&id, &error);
            self.report(&id, ServerPhase::Failed, &format!("{error:#}"));
        }
        true
    }
}

/// Renames the jars of the `broken` mods and returns their names. All or none: with one of them left the server
/// crashes again, and the others would be off for nothing.
fn switch_off(dir: &Dir, broken: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let mods = installed(dir)?;
    let (off, on): (Vec<_>, Vec<_>) = mods.iter().partition(|(_, info)| info.ids.iter().any(|id| broken.contains(id)));
    let found = |id: &String| off.iter().any(|(_, info)| info.ids.contains(id));
    let needed = |id: &String| on.iter().any(|(_, info)| info.needs.contains(id));
    let ids: Vec<&String> = off.iter().flat_map(|(_, info)| &info.ids).collect();
    if !broken.iter().all(found) || ids.iter().any(|id| needed(id)) || !strangers(dir, &ids)? {
        return Ok(Vec::new());
    }
    for (done, (path, _)) in off.iter().enumerate() {
        if let Err(error) = dir.rename(path, dir, format!("{path}{OFF}")) {
            for (back, _) in &off[..done] {
                dir.rename(format!("{back}{OFF}"), dir, back).map_err(|error| explain(back, error))?;
            }
            return Err(explain(path, error));
        }
    }
    Ok(off.iter().map(|(path, _)| path.clone()).collect())
}

/// The jars that are on, with what they say about themselves.
fn installed(dir: &Dir) -> Result<Vec<(String, Mod)>, String> {
    if !(Site { dir }).exists(Path::new(MODS)) {
        return Ok(Vec::new());
    }
    let mut mods = Vec::new();
    for entry in dir.read_dir(MODS).map_err(|error| explain(MODS, error))? {
        let name = entry.map_err(|error| explain(MODS, error))?.file_name().to_string_lossy().into_owned();
        if name.ends_with(JAR) {
            let path = format!("{MODS}/{name}");
            let info = sides::read(contents::open(dir, Path::new(&path))?);
            mods.extend(info.map(|info| (path, info)));
        }
    }
    mods.sort_by(|(a, _), (b, _)| a.cmp(b));
    Ok(mods)
}

/// Whether the world was never played with these mods, or there is none yet. Without a mod its blocks and items
/// are gone for good, so a world that has them, or does not tell, needs its owner.
fn strangers(dir: &Dir, ids: &[&String]) -> Result<bool, String> {
    let site = Site { dir };
    let level = site.entry(&format!("{}/level.dat", world(dir)?))?;
    let name = level.to_string_lossy().into_owned();
    let old = level.with_extension("dat_old");
    if !site.exists(&level) {
        return Ok(!site.exists(&old));
    }
    let mut level = Vec::new();
    let file = GzDecoder::new(contents::open(dir, Path::new(&name))?);
    file.take(MAX_LEVEL).read_to_end(&mut level).map_err(|error| explain(&name, error))?;
    let has = |tag: &[u8]| level.windows(tag.len()).any(|bytes| bytes == tag);
    let listed = |id: &String| {
        let length = u16::try_from(id.len()).unwrap_or(u16::MAX).to_be_bytes();
        has(&[LISTED, &length, id.as_bytes()].concat())
    };
    Ok(has(LISTED) && !ids.iter().any(|id| listed(id)))
}

/// The world's folder.
fn world(dir: &Dir) -> Result<String, String> {
    let mut text = String::new();
    if (Site { dir }).exists(Path::new(PROPERTIES)) {
        let file = contents::open(dir, Path::new(PROPERTIES))?;
        file.take(1 << 20).read_to_string(&mut text).map_err(|error| explain(PROPERTIES, error))?;
    }
    let name = text.lines().find_map(|line| line.trim().strip_prefix("level-name")?.trim_start().strip_prefix('='));
    Ok(name.map(str::trim).filter(|name| !name.is_empty()).unwrap_or("world").to_owned())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};
    use zip::write::SimpleFileOptions;

    use super::*;

    /// A server with `hud`, `lib` and `fine`, which needs `lib`.
    fn server(name: &str) -> Dir {
        let root = std::env::temp_dir().join(format!("demand-mend-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(MODS)).unwrap();
        for (id, needs) in [("hud", ""), ("lib", ""), ("fine", "lib")] {
            let mut jar = zip::ZipWriter::new(std::fs::File::create(root.join(format!("mods/{id}.jar"))).unwrap());
            jar.start_file("META-INF/mods.toml", SimpleFileOptions::default()).unwrap();
            let need = format!("[[dependencies.{id}]]\nmodId=\"{needs}\"\nmandatory=true\nside=\"BOTH\"\n");
            write!(jar, "[[mods]]\nmodId=\"{id}\"\n{need}").unwrap();
            jar.finish().unwrap();
        }
        download::open(&root).unwrap()
    }

    fn play(dir: &Dir, ids: &[&str]) {
        let mut level = GzEncoder::new(Vec::new(), Compression::fast());
        for id in ids {
            level.write_all(&[LISTED, &(id.len() as u16).to_be_bytes(), id.as_bytes()].concat()).unwrap();
        }
        dir.create_dir_all("my world").unwrap();
        dir.write("my world/level.dat", level.finish().unwrap()).unwrap();
        dir.write(PROPERTIES, "motd=x\nlevel-name=my world\n").unwrap();
    }

    fn off(dir: &Dir, ids: &[&str]) -> Vec<String> {
        switch_off(dir, &ids.iter().map(|id| (*id).to_owned()).collect()).unwrap()
    }

    #[test]
    fn a_broken_mod_goes_unless_others_need_it() {
        let dir = server("needs");
        assert!(off(&dir, &["lib"]).is_empty());
        assert!(off(&dir, &["hud", "lib"]).is_empty());
        assert!(off(&dir, &["hud", "unknown"]).is_empty());
        // The second jar cannot be renamed onto a folder, so the first one comes back.
        dir.create_dir("mods/lib.jar.disabled").unwrap();
        assert!(switch_off(&dir, &["fine", "lib"].map(Into::into).into()).is_err());
        assert!(dir.exists("mods/fine.jar") && !dir.exists("mods/fine.jar.disabled"));
        dir.remove_dir("mods/lib.jar.disabled").unwrap();
        assert_eq!(off(&dir, &["hud"]), ["mods/hud.jar"]);
        assert!(dir.exists("mods/hud.jar.disabled") && !dir.exists("mods/hud.jar"));
        assert_eq!(off(&dir, &["fine", "lib"]), ["mods/fine.jar", "mods/lib.jar"]);
    }

    #[test]
    fn a_mod_the_world_was_played_with_stays() {
        let dir = server("world");
        play(&dir, &["hud", "fine"]);
        assert!(off(&dir, &["hud"]).is_empty());
        // Fabric's worlds do not list their mods.
        play(&dir, &[]);
        assert!(off(&dir, &["hud"]).is_empty());
        play(&dir, &["fine"]);
        assert_eq!(off(&dir, &["hud"]), ["mods/hud.jar"]);
    }
}
