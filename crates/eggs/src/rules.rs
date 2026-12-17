//! Laravel validation rules of egg variables, checked the way the panel checks them before saving.
//!
//! Only the rules eggs use are known; any other rule passes, so an egg with an exotic rule still
//! installs and the server, not the form, has the last word.

use regex::RegexBuilder;

use crate::model::Variable;

/// Splits a `required|max:20` rule string. A `regex:` rule keeps any `|` inside its pattern.
pub(crate) fn split(rules: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open_pattern = false;
    for piece in rules.split('|') {
        match out.last_mut() {
            Some(last) if open_pattern => {
                last.push('|');
                last.push_str(piece);
            }
            _ => out.push(piece.trim_start().to_owned()),
        }
        // A space before a `|` can belong to the pattern, so only whole rules are trimmed.
        let last = out.last().map(|rule| rule.trim_end()).unwrap_or_default();
        open_pattern = pattern_of(last).is_some_and(|pattern| closed(pattern).is_none());
    }
    out.into_iter().map(|rule| rule.trim_end().to_owned()).filter(|rule| !rule.is_empty()).collect()
}

impl Variable {
    /// Checks `value` against the variable's rules; the error says what the value must be.
    pub fn check(&self, value: &str) -> Result<(), String> {
        let has = |name: &str| self.rules.iter().any(|rule| rule == name);
        // Laravel, whose rules eggs use, treats a value of only whitespace as missing.
        if value.trim().is_empty() {
            return if has("required") { Err("is required".into()) } else { Ok(()) };
        }
        let numeric = has("integer") || has("int") || has("numeric");
        for rule in &self.rules {
            let (name, argument) = rule.split_once(':').unwrap_or((rule, ""));
            let failure = match name {
                "integer" | "int" if value.parse::<i64>().is_err() => Some("must be a whole number".to_owned()),
                "numeric" if number(value).is_none() => Some("must be a number".to_owned()),
                "boolean" | "bool" if !matches!(value, "true" | "false" | "1" | "0") => {
                    Some("must be true or false".to_owned())
                }
                "min" | "max" | "size" | "between" => size(name, argument, value, numeric),
                "in" if !argument.split(',').any(|option| option == value) => {
                    Some(format!("must be one of: {}", argument.replace(',', ", ")))
                }
                "not_in" if argument.split(',').any(|option| option == value) => Some("is not allowed".to_owned()),
                "alpha" if !value.chars().all(char::is_alphabetic) => Some("must contain only letters".to_owned()),
                "alpha_num" if !value.chars().all(char::is_alphanumeric) => {
                    Some("must contain only letters and digits".to_owned())
                }
                "alpha_dash" if !value.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') => {
                    Some("must contain only letters, digits, dashes and underscores".to_owned())
                }
                "url" if !is_url(value) => Some("must be a URL".to_owned()),
                "regex" | "not_regex" => matches(argument).and_then(|found| {
                    let found = found(value);
                    (found != (name == "regex")).then(|| "has an invalid format".to_owned())
                }),
                _ => None,
            };
            if let Some(failure) = failure {
                return Err(failure);
            }
        }
        Ok(())
    }
}

/// `min`, `max`, `size` and `between` compare numbers for numeric variables and lengths otherwise.
fn size(name: &str, argument: &str, value: &str, numeric: bool) -> Option<String> {
    let bounds: Vec<f64> = argument.split(',').filter_map(|bound| bound.trim().parse().ok()).collect();
    let measured = if numeric { number(value)? } else { value.chars().count() as f64 };
    let unit = if numeric { "" } else { " characters" };
    let shown = |bound: f64| bound.to_string();
    match (name, bounds.as_slice()) {
        ("min", [min]) if measured < *min => Some(format!("must be at least {}{unit}", shown(*min))),
        ("max", [max]) if measured > *max => Some(format!("must be at most {}{unit}", shown(*max))),
        ("size", [exact]) if measured != *exact => Some(format!("must be exactly {}{unit}", shown(*exact))),
        ("between", [min, max]) if measured < *min || measured > *max => {
            Some(format!("must be between {} and {}{unit}", shown(*min), shown(*max)))
        }
        _ => None,
    }
}

/// A finite number: Rust also parses `NaN` and `inf`, which Laravel rejects and every bound would let through.
fn number(value: &str) -> Option<f64> {
    value.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// An absolute HTTP or HTTPS URL with a host.
fn is_url(value: &str) -> bool {
    url::Url::parse(value).is_ok_and(|url| matches!(url.scheme(), "http" | "https") && url.host().is_some())
}

fn pattern_of(rule: &str) -> Option<&str> {
    rule.strip_prefix("regex:").or_else(|| rule.strip_prefix("not_regex:"))
}

/// The body and flags of a PCRE literal such as `/^\d+$/i`, if the engine supports its flags.
fn delimited(pattern: &str) -> Option<(&str, &str)> {
    closed(pattern).filter(|(_, flags)| flags.chars().all(|flag| "imsxuU".contains(flag)))
}

/// The body and flags of a PCRE literal closed by an unescaped delimiter and followed only by letters.
fn closed(pattern: &str) -> Option<(&str, &str)> {
    let delimiter = pattern.chars().next()?;
    let rest = &pattern[delimiter.len_utf8()..];
    let mut escaped = false;
    let mut end = None;
    for (at, c) in rest.char_indices() {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == delimiter {
            end = Some(at);
        }
    }
    let end = end?;
    let flags = &rest[end + delimiter.len_utf8()..];
    flags.chars().all(|flag| flag.is_ascii_alphabetic()).then_some((&rest[..end], flags))
}

/// A matcher for a PCRE literal, or `None` when the Rust engine cannot compile it, so the rule is skipped.
fn matches(pattern: &str) -> Option<impl Fn(&str) -> bool> {
    let (body, flags) = delimited(pattern)?;
    let regex = RegexBuilder::new(body)
        .case_insensitive(flags.contains('i'))
        .multi_line(flags.contains('m'))
        .dot_matches_new_line(flags.contains('s'))
        .ignore_whitespace(flags.contains('x'))
        .build()
        .ok()?;
    Some(move |value: &str| regex.is_match(value))
}
