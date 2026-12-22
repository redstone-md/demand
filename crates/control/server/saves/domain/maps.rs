//! Which of a map's files suits a server.

use voltrs::prelude::*;

use crate::plugins::domain::exact_game_version;

/// How a map's Minecraft versions compare with the server's.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum MapFit {
    /// Made for the server's version.
    Exact,
    /// Made for an earlier version: the server updates the world when it loads it.
    Older,
    /// The map, or the server, names no version.
    Unknown,
    /// Made for a later version, which the server cannot load.
    Newer,
}

impl MapFit {
    pub fn of<'a>(made_for: impl Iterator<Item = &'a str>, server: Option<&str>) -> Self {
        let Some(server) = server.and_then(numbers) else { return Self::Unknown };
        // Snapshots of a release count as the release.
        let versions = made_for.filter_map(|version| numbers(version.split('-').next().unwrap_or_default()));
        match versions.map(|version| version.cmp(&server)).fold(None, |best, order| {
            Some(match (best, order) {
                (Some(Self::Exact), _) | (_, std::cmp::Ordering::Equal) => Self::Exact,
                (Some(Self::Older), _) | (_, std::cmp::Ordering::Less) => Self::Older,
                _ => Self::Newer,
            })
        }) {
            Some(fit) => fit,
            None => Self::Unknown,
        }
    }
}

/// The releases among `versions`, the latest first.
pub fn newest_first<'a>(versions: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut known: Vec<_> = versions.filter_map(|version| Some((numbers(version)?, version.to_owned()))).collect();
    known.sort_unstable_by(|a, b| b.cmp(a));
    known.dedup();
    known.into_iter().map(|(_, version)| version).collect()
}

/// `1.21` and `1.21.0` are the same release.
fn numbers(version: &str) -> Option<Vec<u32>> {
    let mut parts: Vec<u32> = exact_game_version(version)?.split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
    while parts.last() == Some(&0) {
        parts.pop();
    }
    Some(parts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_map_fits_the_version_it_was_made_for_and_later_ones() {
        let fit = |versions: &[&str], server| MapFit::of(versions.iter().copied(), server);
        assert_eq!(fit(&["1.20.4", "1.21.4"], Some("1.21.4")), MapFit::Exact);
        assert_eq!(fit(&["1.21-Snapshot"], Some("1.21")), MapFit::Exact);
        assert_eq!(fit(&["1.21.10", "1.9.4"], Some("1.21.4")), MapFit::Older);
        assert_eq!(fit(&["26.1", "1.21.10"], Some("1.21.4")), MapFit::Newer);
        assert_eq!(fit(&["26.1"], None), MapFit::Unknown);
        assert_eq!(fit(&[], Some("26.1")), MapFit::Unknown);
        let versions = ["1.9", "26.1", "1.21.10", "1.21.4-Snapshot", "1.21.4", "1.9"];
        assert_eq!(newest_first(versions.into_iter()), ["26.1", "1.21.10", "1.21.4", "1.9"]);
    }
}
