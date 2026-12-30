//! What the source of a Rust plugin tells about it: its name, version, the plugins it needs, and its permissions.

use std::sync::LazyLock;

use regex::Regex;

/// A pattern written here, so it always compiles.
fn pattern(text: &str) -> Regex {
    #[expect(clippy::expect_used, reason = "the patterns are constants the tests below run")]
    Regex::new(text).expect("a valid pattern")
}

static INFO: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#"\[\s*Info\s*\(\s*"([^"]*)"\s*,\s*"([^"]*)"\s*,\s*"?([0-9][^")]*)"#));
static REQUIRES: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?mi)^\s*//\s*Requires:\s*(\w+)"));
static REFERENCES: LazyLock<Regex> = LazyLock::new(|| {
    pattern(
        r"\[\s*PluginReference[^\]]*\]\s*(?:(?:private|public|internal|protected|readonly|static)\s+)*Plugin\s+([^;{]+)",
    )
});
static REGISTERED: LazyLock<Regex> =
    LazyLock::new(|| pattern(r#"RegisterPermission\s*\(\s*(?:"([^"]+)"|([\w.]+))\s*,"#));
static NAMED: LazyLock<Regex> = LazyLock::new(|| pattern(r#"(\w+)\s*=\s*"([^"\r\n]+)""#));

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginSource {
    pub title: String,
    pub author: String,
    pub version: String,
    /// Plugins it does not load without, by class name.
    pub requires: Vec<String>,
    /// Plugins it works together with when they are there.
    pub works_with: Vec<String>,
    /// Permissions it checks, such as `vanish.allow`.
    pub permissions: Vec<String>,
}

impl PluginSource {
    /// Reads the source of the plugin with the class name `name`. What cannot be told from the text is left out.
    pub fn read(name: &str, text: &str) -> Self {
        let (title, author, version) = INFO
            .captures(text)
            .map(|found| (found[1].to_owned(), found[2].to_owned(), found[3].trim().to_owned()))
            .unwrap_or_default();
        let mut requires: Vec<String> = REQUIRES.captures_iter(text).map(|found| found[1].to_owned()).collect();
        requires.sort();
        requires.dedup();
        let mut works_with: Vec<String> = REFERENCES
            .captures_iter(text)
            .flat_map(|found| found[1].split(',').map(first_word).collect::<Vec<_>>())
            .filter(|other| !other.is_empty() && !requires.contains(other))
            .collect();
        works_with.sort();
        works_with.dedup();
        Self { title, author, version, requires, works_with, permissions: permissions(name, text) }
    }
}

/// `Kits = null` → `Kits`.
fn first_word(text: &str) -> String {
    text.trim().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect()
}

/// Oxide refuses a permission that does not start with its plugin's name, which tells permissions from other texts.
fn permissions(name: &str, text: &str) -> Vec<String> {
    let prefix = format!("{}.", name.to_lowercase());
    let named: Vec<(&str, &str)> = NAMED
        .captures_iter(text)
        .filter_map(|found| Some((found.get(1)?.as_str(), found.get(2)?.as_str())))
        .filter(|(_, value)| value.to_lowercase().starts_with(&prefix))
        .collect();
    let mut found: Vec<String> = Vec::new();
    for call in REGISTERED.captures_iter(text) {
        if let Some(literal) = call.get(1) {
            found.push(literal.as_str().to_owned());
        } else if let Some(path) = call.get(2) {
            let own = path.as_str().rsplit('.').next().unwrap_or_default();
            found.extend(named.iter().filter(|(name, _)| *name == own).map(|(_, value)| (*value).to_owned()));
        }
    }
    // Some register a whole list of them in a loop; their names still say what they are.
    let called = |name: &str| name.to_lowercase().contains("perm");
    found.extend(named.iter().filter(|(name, _)| called(name)).map(|(_, value)| (*value).to_owned()));
    let mut found: Vec<String> = found.iter().filter_map(|value| permission_of(name, value)).collect();
    found.sort();
    found.dedup();
    found
}

/// `value` as a permission of the plugin `name`, in lower case as Oxide keeps them; `None` when it is not one.
pub fn permission_of(name: &str, value: &str) -> Option<String> {
    let value = value.trim().to_lowercase();
    let rest = value.strip_prefix(&name.to_lowercase())?.strip_prefix('.')?;
    let valid = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    (!rest.is_empty() && value.len() <= 128 && rest.chars().all(valid)).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KITS: &str = r#"
// Requires: ImageLibrary
namespace Oxide.Plugins {
    [Info("Rust Kits", "k1lly0u", "4.4.10"), Description("Kits")]
    class Kits : RustPlugin {
        [PluginReference]
        private Plugin CopyPaste, ImageLibrary, Economics = null;
        [PluginReference] Plugin ServerRewards;
        private const string ADMIN = "kits.admin";
        private const string UI_MENU = "kits.menu";
        private const string permissionVip = "Kits.VIP";
        void Init() {
            permission.RegisterPermission(ADMIN, this);
            permission.RegisterPermission("kits.use", this);
            permission.RegisterPermission("other.use", this);
        }
    }
}"#;

    #[test]
    fn the_source_tells_the_version_needs_and_permissions() {
        let source = PluginSource::read("Kits", KITS);
        assert_eq!((source.title.as_str(), source.author.as_str()), ("Rust Kits", "k1lly0u"));
        assert_eq!(source.version, "4.4.10");
        assert_eq!(source.requires, ["ImageLibrary"]);
        assert_eq!(source.works_with, ["CopyPaste", "Economics", "ServerRewards"]);
        // The name of a window is not a permission, however it looks.
        assert_eq!(source.permissions, ["kits.admin", "kits.use", "kits.vip"]);
    }

    #[test]
    fn a_permission_cannot_carry_a_second_command() {
        assert_eq!(permission_of("Kits", "Kits.Gold").as_deref(), Some("kits.gold"));
        for value in ["kits.", "kitsx.a", "kits.a; quit", "kits.a b", "kits.a\nquit"] {
            assert_eq!(permission_of("Kits", value), None, "{value:?}");
        }
    }
}
