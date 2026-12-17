//! Config file patches applied before every start: `server-port` in `server.properties` and the like.
//!
//! Only the line-based parsers are applied here; structured ones (yaml, json, ini, xml) are skipped and
//! reported, so the server still starts with the file as the game wrote it.

use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, bail};
use demand_protocol::v1::FilePatch;

/// Applies `patches` under `root`, returning the paths it skipped because their parser is not supported.
pub async fn apply(root: &Path, patches: &[FilePatch]) -> Result<Vec<String>> {
    let mut skipped = Vec::new();
    for patch in patches {
        let path = inside(root, &patch.path)?;
        let text = match tokio::fs::read_to_string(&path).await {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error).with_context(|| format!("cannot read {}", patch.path)),
        };
        let patched = match patch.parser.as_str() {
            "properties" => properties(&text, patch),
            "file" => prefixed(&text, patch),
            _ => {
                skipped.push(patch.path.clone());
                continue;
            }
        };
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&path, patched).await.with_context(|| format!("cannot write {}", patch.path))?;
    }
    Ok(skipped)
}

/// `root` joined with a relative path that cannot leave it.
fn inside(root: &Path, relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative.trim_start_matches('/'));
    if path.components().any(|part| !matches!(part, Component::Normal(_))) {
        bail!("{relative} is outside the server's files");
    }
    Ok(root.join(path))
}

/// `key=value` lines: replaces the value of each key, appending keys the file lacks.
fn properties(text: &str, patch: &FilePatch) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let mut keys: Vec<&String> = patch.values.keys().collect();
    keys.sort();
    for key in keys {
        let line = format!("{key}={}", patch.values[key]);
        match lines.iter_mut().find(|existing| existing.split('=').next().map(str::trim) == Some(key.as_str())) {
            Some(existing) => *existing = line,
            None => lines.push(line),
        }
    }
    lines.join("\n") + "\n"
}

/// Plain text, as Wings does it: every line that starts with a key becomes that key's value.
fn prefixed(text: &str, patch: &FilePatch) -> String {
    let lines: Vec<String> = text
        .lines()
        .map(|line| match patch.values.iter().find(|(key, _)| line.starts_with(key.as_str())) {
            Some((_, value)) => value.clone(),
            None => line.to_owned(),
        })
        .collect();
    lines.join("\n") + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn patch(parser: &str, values: &[(&str, &str)]) -> FilePatch {
        FilePatch {
            path: "server.properties".into(),
            parser: parser.into(),
            values: values.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())).collect(),
        }
    }

    #[test]
    fn properties_keep_other_lines_and_add_missing_keys() {
        let text = "#comment\nserver-port=25565\nmotd=hi\n";
        let patched = properties(text, &patch("properties", &[("server-port", "25570"), ("query.port", "25570")]));
        assert_eq!(patched, "#comment\nserver-port=25570\nmotd=hi\nquery.port=25570\n");
    }

    #[test]
    fn paths_that_leave_the_server_directory_are_refused() {
        assert!(inside(Path::new("/data"), "../etc/passwd").is_err());
        assert_eq!(inside(Path::new("/data"), "/config/a.txt").unwrap(), Path::new("/data/config/a.txt"));
    }
}
