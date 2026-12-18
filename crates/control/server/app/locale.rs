//! The page language carried through flows that leave the site, such as OAuth, and back.

/// A locale code such as `ru` or `pt-br`, or empty. Anything else is dropped, so a path built from it stays a
/// relative path on this site.
pub fn plain_locale(text: Option<&str>) -> String {
    let text = text.unwrap_or_default();
    let valid = (2..=10).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-');
    if valid { text.to_owned() } else { String::new() }
}

/// `path` under the locale's prefix; volt redirects the default locale's prefix to the plain path. A path that
/// already carries the prefix, such as a `next` copied from a localized page, is kept as it is.
pub fn localized(locale: &str, path: &str) -> String {
    let prefixed = path
        .strip_prefix('/')
        .and_then(|rest| rest.strip_prefix(locale))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']));
    if locale.is_empty() || prefixed { path.to_owned() } else { format!("/{locale}{path}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_plain_locale_shapes_the_path() {
        assert_eq!(localized(&plain_locale(Some("ru")), "/storage"), "/ru/storage");
        assert_eq!(localized(&plain_locale(None), "/storage"), "/storage");
        // A destination already in the locale is not prefixed twice; a path that only starts with its letters is.
        assert_eq!(localized("ru", "/ru/settings?tab=1"), "/ru/settings?tab=1");
        assert_eq!(localized("ru", "/ru"), "/ru");
        assert_eq!(localized("ru", "/rules"), "/ru/rules");
        for hostile in ["/evil.example", "ru/../x", "//evil", "RU", "ru?x=1"] {
            assert_eq!(localized(&plain_locale(Some(hostile)), "/storage"), "/storage", "{hostile}");
        }
    }
}
