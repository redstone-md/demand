//! What an archive may hold and which part of it is taken, decided before anything is written.

use std::path::{Component, Path, PathBuf};

use zip::ZipArchive;
use zip::result::ZipError;

/// A misbehaving control plane cannot ask for more.
const HARD_BYTES: u64 = 64 << 30;
const HARD_FILES: u32 = 1_000_000;
/// Files macOS adds to every archive.
const RUBBISH: &str = "__MACOSX";
const S_IFMT: u32 = 0o170_000;
const S_IFLNK: u32 = 0o120_000;

/// One entry to unpack: its number in the archive and its path below the target folder.
pub struct Item {
    pub index: usize,
    pub path: PathBuf,
    pub folder: bool,
}

pub struct Limits {
    pub bytes: u64,
    pub files: u32,
}

impl Limits {
    pub fn new(max_bytes: u64, max_files: u32) -> Self {
        let or_hard = |value: u64, hard: u64| if value == 0 { hard } else { value.min(hard) };
        Self {
            bytes: or_hard(max_bytes, HARD_BYTES),
            files: or_hard(u64::from(max_files), u64::from(HARD_FILES)) as u32,
        }
    }
}

/// Lists the entries to unpack and their size as the archive states it. An entry that points out of the archive
/// refuses the whole of it; links are left out.
pub fn plan<R: std::io::Read + std::io::Seek>(
    archive: &mut ZipArchive<R>,
    holding: &str,
    limits: &Limits,
) -> Result<(Vec<Item>, u64), String> {
    if archive.len() as u64 > u64::from(limits.files) {
        return Err(format!("The archive holds more than {} files.", limits.files));
    }
    let mut found = Vec::new();
    for index in 0..archive.len() {
        let entry = archive.by_index_raw(index).map_err(broken)?;
        if entry.unix_mode().is_some_and(|mode| mode & S_IFMT == S_IFLNK) {
            continue;
        }
        let Some(path) = inside(&entry.name().map_err(broken)?) else {
            return Err("The archive holds a path that leads out of it.".into());
        };
        if path.as_os_str().is_empty() || path.starts_with(RUBBISH) {
            continue;
        }
        if entry.encrypted() {
            return Err("The archive is protected with a password.".into());
        }
        let item = Item { index, path, folder: entry.is_dir() };
        found.push((item, entry.size()));
    }
    if !holding.is_empty() {
        let base = folder_with(holding, found.iter().filter(|(item, _)| !item.folder).map(|(item, _)| &*item.path))
            .ok_or_else(|| format!("The archive holds no {holding}."))?;
        found = found
            .into_iter()
            .filter_map(|(item, size)| {
                let path = item.path.strip_prefix(&base).ok()?.to_owned();
                (!path.as_os_str().is_empty()).then_some((Item { path, ..item }, size))
            })
            .collect();
    }
    if found.is_empty() {
        return Err("The archive is empty.".into());
    }
    let bytes = found.iter().fold(0u64, |total, (_, size)| total.saturating_add(*size));
    if bytes > limits.bytes {
        return Err(too_large(limits));
    }
    Ok((found.into_iter().map(|(item, _)| item).collect(), bytes))
}

pub fn too_large(limits: &Limits) -> String {
    format!("The archive unpacks to more than {} MiB.", limits.bytes >> 20)
}

pub fn broken(error: ZipError) -> String {
    match error {
        ZipError::InvalidArchive(_) => "This is not a ZIP archive, or it is damaged.".into(),
        ZipError::UnsupportedArchive(_) => {
            "The archive uses a format that cannot be read; pack it as a plain ZIP.".into()
        }
        other => format!("Cannot read the archive: {other}"),
    }
}

/// An entry's path when it stays inside; Windows tools may write `\` between the parts.
fn inside(name: &str) -> Option<PathBuf> {
    let name = name.replace('\\', "/");
    if name.contains('\0') || name.starts_with('/') {
        return None;
    }
    let mut path = PathBuf::new();
    for part in Path::new(&name).components() {
        match part {
            Component::Normal(part) => path.push(part),
            Component::CurDir => {}
            _ => return None,
        }
    }
    Some(path)
}

/// The folder nearest the root that holds a file named `name`; of several at one level the shortest name wins,
/// which prefers `world` to `world_nether`.
fn folder_with<'a>(name: &str, files: impl Iterator<Item = &'a Path>) -> Option<PathBuf> {
    files
        .filter(|path| path.file_name().is_some_and(|file| file == name))
        .filter_map(Path::parent)
        .min_by_key(|folder| (folder.components().count(), folder.as_os_str().len(), folder.as_os_str().to_owned()))
        .map(Path::to_owned)
}
