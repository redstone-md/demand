//! The page language carried through flows that leave the site, such as OAuth, and back.

/// A locale code such as `ru` or `pt-br`, or empty. Anything else is dropped, so a path built from it stays a
/// relative path on this site.
pub fn plain_locale(text: Option<&str>) -> String {
    let text = text.unwrap_or_default();
    let valid = (2..=10).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-');
    if valid { text.to_owned() } else { String::new() }
}

/// `path` under the locale's prefix; volt redirects the default locale's prefix to the plain path.
pub fn localized(locale: &str, path: &str) -> String {
    if locale.is_empty() { path.to_owned() } else { format!("/{locale}{path}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_locale_shapes_the_path() {
        assert_eq!(localized(&plain_locale(Some("ru")), "/storage"), "/ru/storage");
        assert_eq!(localized(&plain_locale(None), "/storage"), "/storage");
        for hostile in ["/evil.example", "ru/../x", "//evil", "RU", "ru?x=1"] {
            assert_eq!(localized(&plain_locale(Some(hostile)), "/storage"), "/storage", "{hostile}");
        }
    }
}
