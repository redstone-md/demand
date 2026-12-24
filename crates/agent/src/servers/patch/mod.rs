//! Config file patches applied before every start: `server-port` in `server.properties` and the like.
//!
//! A file that cannot be patched is left as it is and reported, so the server still starts.

mod ini;
mod tree;
mod xml;

use std::path::Path;

use anyhow::{Context, Result, bail};
use demand_protocol::v1::FilePatch;
use serde_json::Value;

use super::files::inside;

const BOM: char = '\u{feff}';

/// Applies `patches` under `root`, returning why it left files alone.
pub async fn apply(root: &Path, patches: &[FilePatch]) -> Result<Vec<String>> {
    let mut skipped = Vec::new();
    for patch in patches {
        let path = inside(root, &patch.path)?;
        let text = match tokio::fs::read_to_string(&path).await {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(error) if error.kind() == std::io::ErrorKind::InvalidData => {
                skipped.push(format!("{} is not UTF-8", patch.path));
                continue;
            }
            Err(error) => return Err(error).with_context(|| format!("cannot read {}", patch.path)),
        };
        let patched = match patched(&text, patch) {
            Ok(patched) => patched,
            Err(error) => {
                skipped.push(format!("{}: {error:#}", patch.path));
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

fn patched(text: &str, patch: &FilePatch) -> Result<String> {
    // Windows games write one, and no parser expects it.
    let (bom, text) = text.strip_prefix(BOM).map_or(("", text), |rest| ("\u{feff}", rest));
    let patched = match patch.parser.as_str() {
        "properties" => properties(text, patch),
        "file" => prefixed(text, patch),
        "ini" => ini::apply(text, patch),
        // A game may take a file with only these values for a whole one, so it writes the first one itself.
        "json" | "yaml" | "xml" if text.trim().is_empty() => bail!("the game has not written it yet"),
        "json" => {
            let mut file: Value = serde_json::from_str(text)?;
            tree::apply(&mut file, patch);
            serde_json::to_string_pretty(&file)? + "\n"
        }
        "yaml" => {
            let mut file: Value = serde_saphyr::from_str(text)?;
            tree::apply(&mut file, patch);
            serde_saphyr::to_string(&file)?
        }
        "xml" => xml::apply(text, patch)?,
        other => bail!("this agent does not know the format {other}"),
    };
    Ok(format!("{bom}{patched}"))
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

    pub fn patch(parser: &str, values: &[(&str, &str)]) -> FilePatch {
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
    fn a_file_the_game_has_not_written_or_broke_is_left_alone() {
        let values = [("network.port", "7777")];
        assert!(patched("", &patch("json", &values)).is_err());
        assert!(patched("{", &patch("json", &values)).is_err());
        let yaml = patched("\u{feff}network:\n  port: 1\n  name: \"1\"\n", &patch("yaml", &values)).unwrap();
        assert_eq!(yaml, "\u{feff}network:\n  port: 7777\n  name: \"1\"\n");
    }
}
