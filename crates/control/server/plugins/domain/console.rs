//! What Oxide and Carbon print about plugins and permissions.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

fn pattern(text: &str) -> Regex {
    Regex::new(text).expect("a valid pattern")
}

static OXIDE_ERROR: LazyLock<Regex> = LazyLock::new(|| pattern(r"Error while compiling (\w+): (.+)"));
static CARBON_ERROR: LazyLock<Regex> = LazyLock::new(|| pattern(r"Failed compiling '(\w+)\.cs'"));
/// Carbon numbers the reasons on the lines after.
static CARBON_REASON: LazyLock<Regex> = LazyLock::new(|| pattern(r"^\s*1\. (.+)"));
/// Carbon itself failed, not the plugin's code; most often loading it again helps.
static CARBON_CRASH: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"Threading compilation failed for '(?:[^']*/)?(\w+)\.cs' \[[^\]]*\] \((.+)\)"));
static CARBON_NEEDS: LazyLock<Regex> =
    LazyLock::new(|| pattern(r"Couldn't find required plugin '([^']+)' for '(\w+)'"));
static COMPILED: LazyLock<Regex> = LazyLock::new(|| pattern(r"(\w+) was compiled successfully"));
static LOADED: LazyLock<Regex> = LazyLock::new(|| pattern(r"(?:Loaded|Unloaded) plugin (.+?) v\d"));

/// Why plugins did not load, by class name, from the console's `lines`; a later success takes the reason back. The
/// game tells of a success with the plugin's title, so `titles` has the class name and title of the known ones.
pub fn load_problems<'a>(lines: impl IntoIterator<Item = &'a str>, titles: &[(&str, &str)]) -> HashMap<String, String> {
    let mut problems = HashMap::new();
    let mut failed: Option<String> = None;
    for line in lines {
        if let Some(found) = OXIDE_ERROR.captures(line) {
            problems.insert(found[1].to_owned(), found[2].trim().to_owned());
        } else if let Some(found) = CARBON_CRASH.captures(line) {
            problems.insert(found[1].to_owned(), found[2].to_owned());
        } else if let Some(found) = CARBON_ERROR.captures(line) {
            failed = Some(found[1].to_owned());
        } else if let Some(found) = CARBON_REASON.captures(line) {
            if let Some(name) = failed.take() {
                problems.insert(name, found[1].trim().to_owned());
            }
        } else if let Some(found) = CARBON_NEEDS.captures(line) {
            problems.insert(found[2].to_owned(), format!("Missing dependency: {}", &found[1]));
        } else if let Some(found) = COMPILED.captures(line) {
            problems.remove(&found[1]);
        } else if let Some(found) = LOADED.captures(line) {
            // Without a known title: it is the class name with spaces for nearly every plugin.
            let title = plain(&found[1]);
            let titled = |name: &str| titles.iter().any(|(class, own)| *class == name && plain(own) == title);
            problems.retain(|name, _| plain(name) != title && !titled(name));
        }
    }
    problems
}

fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The line with the permissions of `group` in the answer to `show group`; `None` while it is still coming.
pub fn group_line<'a>(group: &str, lines: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let oxide = format!("Group '{group}' permissions:");
    let carbon = format!("Group {group} has ");
    let mut lines = lines.into_iter();
    let mut in_carbon = false;
    lines.find(|line| {
        in_carbon |= line.contains(&carbon);
        line.contains(&oxide) || (in_carbon && line.contains("and has ") && line.contains(" permissions:"))
    })?;
    lines.next()
}

/// The permissions in such a line.
pub fn permissions_in(line: &str) -> Vec<String> {
    // Oxide says in words that there are none.
    let permission = |part: &&str| !part.is_empty() && !part.contains(char::is_whitespace);
    line.split(',').map(str::trim).filter(permission).map(str::to_lowercase).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_keeps_its_reason_until_it_loads() {
        let oxide = [
            "Error while compiling Broken: The name 'Foo' does not exist in the current context | Line: 1, Pos: 101",
            "Error while compiling Needy: Missing dependency: NoSuchThing",
            "Error while compiling ImageLibrary: ; expected | Line: 3, Pos: 1",
            "Loaded plugin Image Library v2.0.69 by Absolut & k1lly0u",
        ];
        let problems = load_problems(oxide, &[]);
        assert_eq!(problems.len(), 2);
        assert!(problems["Broken"].starts_with("The name 'Foo'"));
        assert_eq!(problems["Needy"], "Missing dependency: NoSuchThing");

        let carbon = [
            "Failed compiling 'Broken.cs':",
            "  1. The name 'Foo' does not exist in the current context [CS0103]",
            "     (Broken 110 line 1)",
            " Couldn't find required plugin 'NoSuchThing' for 'Needy', retrying..",
            "Failed compiling 'Kits.cs':",
            "  1. ; expected [CS1002]",
            "Requested 'Kits' for compilation",
            "Threading compilation failed for '/home/container/carbon/plugins/Vanish.cs' [Thread Pool Worker|26] (Circularity when resolving exported type: 'System.Object')",
        ];
        let problems = load_problems(carbon, &[]);
        assert_eq!(problems.len(), 4, "Kits is only being tried again");
        let loaded = carbon.into_iter().chain(["Loaded plugin Rust Kits v4.4.0 by k1lly0u"]);
        assert!(!load_problems(loaded, &[("Kits", "Rust Kits")]).contains_key("Kits"));
        assert_eq!(problems["Vanish"], "Circularity when resolving exported type: 'System.Object'");
        assert_eq!(problems["Broken"], "The name 'Foo' does not exist in the current context [CS0103]");
        assert_eq!(problems["Needy"], "Missing dependency: NoSuchThing");
    }

    #[test]
    fn permissions_of_a_group_are_read_from_both_frameworks() {
        let oxide = ["Group 'default' players:", "No players currently in group", "", "Group 'default' permissions:"];
        assert_eq!(group_line("default", oxide), None, "the answer is still coming");
        let group_permissions = |group: &str, lines: Vec<&'static str>| group_line(group, lines).map(permissions_in);
        let whole = |last| oxide.into_iter().chain([last]).collect();
        assert_eq!(group_permissions("default", whole("vanish.allow, kits.admin")).unwrap().len(), 2);
        assert!(group_permissions("default", whole("No permissions currently granted")).unwrap().is_empty());
        let carbon = ["Group default has 0 users:", "  ", "and has 1 permissions:", "  vanish.allow"];
        assert_eq!(group_permissions("default", carbon.to_vec()).unwrap(), ["vanish.allow"]);
        assert_eq!(group_permissions("admin", carbon.to_vec()), None);
    }
}
