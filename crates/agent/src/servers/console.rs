//! Reading what a server prints, and the stop signals eggs name.

/// Wings' spellings: `^C` and `^SIGINT` interrupt; unknown names kill.
pub fn signal_name(signal: &str) -> String {
    match signal.to_ascii_uppercase().as_str() {
        "C" | "SIGINT" => "SIGINT".into(),
        "SIGTERM" => "SIGTERM".into(),
        "SIGABRT" => "SIGABRT".into(),
        _ => "SIGKILL".into(),
    }
}

pub fn last_line(output: &str) -> String {
    output.lines().map(str::trim).rfind(|line| telling(line)).unwrap_or_default().chars().take(300).collect()
}

/// A console line worth showing as the reason of a failure: not blank and not a stack frame
/// such as Java's `at …` and `... 28 more`, which end most crash logs and say nothing alone.
pub fn telling(line: &str) -> bool {
    !line.is_empty() && !line.starts_with("at ") && !line.starts_with("...")
}
