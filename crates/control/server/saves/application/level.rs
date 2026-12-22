//! What a Minecraft world says about itself, for its card: name, version, seed and icon.

use std::io::Read;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;

use super::disk::Disk;

/// `level.dat` is a few kilobytes; one that unpacks to more is not read further.
const MAX_LEVEL: u64 = 8 << 20;
/// Icons are 64 pixels square; a larger file would slow the page down.
const MAX_ICON: usize = 96 << 10;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Level {
    pub name: Option<String>,
    pub version: Option<String>,
    pub seed: Option<i64>,
}

#[derive(Deserialize)]
struct Document {
    #[serde(rename = "Data")]
    data: Data,
}

/// Old worlds lack some of these, and new versions moved others, so each may be absent.
#[derive(Deserialize)]
struct Data {
    #[serde(rename = "LevelName")]
    name: Option<String>,
    #[serde(rename = "Version")]
    version: Option<Version>,
    #[serde(rename = "RandomSeed")]
    seed: Option<i64>,
    #[serde(rename = "WorldGenSettings")]
    generation: Option<Generation>,
}

#[derive(Deserialize)]
struct Version {
    #[serde(rename = "Name")]
    name: Option<String>,
}

#[derive(Deserialize)]
struct Generation {
    seed: Option<i64>,
}

impl Level {
    /// The world in `folder`; `None` when it has no readable `level.dat`.
    pub async fn read(disk: &Disk, folder: &str) -> Option<Self> {
        if let Ok(Some(bytes)) = disk.read(&format!("{folder}/level.dat")).await
            && let Some(level) = Self::parse(&bytes)
        {
            return Some(level);
        }
        // Bedrock writes another format, but its name in a text file as well.
        let name = disk.read(&format!("{folder}/levelname.txt")).await.ok()??;
        Some(Self { name: String::from_utf8(name).ok().map(|name| name.trim().to_owned()), ..Self::default() })
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let mut text = Vec::new();
        flate2::read::GzDecoder::new(bytes).take(MAX_LEVEL).read_to_end(&mut text).ok()?;
        let Document { data } = fastnbt::from_bytes(&text).ok()?;
        Some(Self {
            name: data.name.filter(|name| !name.trim().is_empty()),
            // Map editors write their own name here.
            version: data
                .version
                .and_then(|version| version.name)
                .filter(|name| name.starts_with(|c: char| c.is_ascii_digit())),
            seed: data.generation.and_then(|generation| generation.seed).or(data.seed),
        })
    }
}

/// The world's picture as a `data:` URL.
pub async fn icon(disk: &Disk, folder: &str) -> Option<String> {
    for (file, kind) in [("icon.png", "png"), ("world_icon.jpeg", "jpeg")] {
        if let Ok(Some(bytes)) = disk.read(&format!("{folder}/{file}")).await
            && bytes.len() <= MAX_ICON
        {
            return Some(format!("data:image/{kind};base64,{}", STANDARD.encode(bytes)));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::io::Write;

    use fastnbt::Value;

    use super::*;

    #[test]
    fn a_level_is_read_whatever_else_it_holds() {
        let map = |items: &[(&str, Value)]| {
            Value::Compound(
                items.iter().map(|(key, value)| ((*key).to_owned(), value.clone())).collect::<HashMap<_, _>>(),
            )
        };
        let data = map(&[
            ("LevelName", Value::String("Old Home".into())),
            ("Version", map(&[("Name", Value::String("1.21.4".into())), ("Id", Value::Int(4189))])),
            ("WorldGenSettings", map(&[("seed", Value::Long(-7)), ("dimensions", map(&[]))])),
            ("Time", Value::Long(5)),
        ]);
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packed.write_all(&fastnbt::to_bytes(&map(&[("Data", data)])).unwrap()).unwrap();
        let level = Level::parse(&packed.finish().unwrap()).unwrap();
        let expected = Level { name: Some("Old Home".into()), version: Some("1.21.4".into()), seed: Some(-7) };
        assert_eq!(level, expected);
        assert_eq!(Level::parse(b"not a world"), None);
    }
}
