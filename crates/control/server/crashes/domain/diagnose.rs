//! Reading why a server crashed from its exit and last console lines. Rules go from what is certain to what is
//! only likely, since a crash often prints several errors; what no rule knows stays `Unknown`.

use voltrs::prelude::*;

use super::Crash;

#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Cause {
    OutOfMemory,
    DiskFull,
    Eula,
    JavaVersion,
    PortInUse,
    MissingFile,
    /// A mod or plugin, or a dependency of one.
    Addon,
    Unknown,
}

/// The reason and what it was read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnosis {
    pub cause: Cause,
    /// The line that gave it away; `None` when nothing printed did.
    pub evidence: Option<String>,
    /// The Java version the server asked for, when a wrong one is the reason and the line names it.
    pub java: Option<u32>,
}

/// Lower-case fragments of the lines each reason prints, in the order the reasons are tried.
const SIGNS: [(Cause, &[&str]); 7] = [
    (
        Cause::OutOfMemory,
        &[
            "java.lang.outofmemoryerror",
            "insufficient memory for the java runtime",
            "std::bad_alloc",
            "cannot allocate memory",
        ],
    ),
    (Cause::DiskFull, &["no space left on device", "disk quota exceeded"]),
    (Cause::Eula, &["you need to agree to the eula"]),
    (
        Cause::JavaVersion,
        &[
            "unsupportedclassversionerror",
            "compiled by a more recent version of the java runtime",
            "requires running the server with java",
            "unsupported java detected",
            "server vm' (java)",
        ],
    ),
    (
        Cause::PortInUse,
        &["failed to bind to port", "address already in use", "port is already allocated", "eaddrinuse"],
    ),
    (
        Cause::MissingFile,
        &[
            "unable to access jarfile",
            "could not find or load main class",
            "cannot find module",
            "executable file not found",
        ],
    ),
    (
        Cause::Addon,
        &[
            "incompatible mods found",
            "mod resolution failed",
            "some of your mods are incompatible",
            "missing or unsupported mandatory dependencies",
            "has failed to load correctly",
            "modloadingexception",
            "loadingfailedexception",
            "mixin apply for mod",
            "could not execute entrypoint",
            "error occurred while enabling",
            "could not load 'plugins",
            "unknowndependencyexception",
        ],
    ),
];
/// A shell's exit code for a command it did not find.
const NOT_FOUND: i64 = 127;
/// Class files of Java 21 have version 65, and so on.
const CLASS_VERSION_OFFSET: u32 = 44;

pub fn diagnose(crash: &Crash) -> Diagnosis {
    let texts: Vec<&str> = crash.lines.iter().map(String::as_str).chain([crash.error.as_str()]).collect();
    let find = |signs: &[&str]| {
        let gives_away = |text: &&&str| {
            let text = text.to_lowercase();
            signs.iter().any(|sign| text.contains(sign))
        };
        texts.iter().find(gives_away).map(|text| text.trim().to_owned())
    };
    if crash.oom_killed {
        return Diagnosis { cause: Cause::OutOfMemory, evidence: None, java: None };
    }
    for (cause, signs) in SIGNS {
        if let Some(line) = find(signs) {
            let java = if cause == Cause::JavaVersion { java_version(&line) } else { None };
            return Diagnosis { cause, evidence: Some(line), java };
        }
    }
    let evidence = if crash.exit_code == Some(NOT_FOUND) { find(&["not found", "no such file"]) } else { None };
    let cause = if evidence.is_some() { Cause::MissingFile } else { Cause::Unknown };
    Diagnosis { cause, evidence, java: None }
}

/// The Java version a line asks for: named after "Java", or as the first class file version, which is the one
/// the code was compiled for.
fn java_version(line: &str) -> Option<u32> {
    let number_after = |word: &str| {
        let rest = &line[line.find(word)? + word.len()..];
        let digits: String = rest.trim_start().chars().take_while(char::is_ascii_digit).collect();
        digits.parse::<u32>().ok()
    };
    let class = number_after("class file version").and_then(|version| version.checked_sub(CLASS_VERSION_OFFSET));
    class.or_else(|| number_after("with Java")).or_else(|| number_after("requires version"))
}

#[cfg(test)]
mod tests {
    use super::super::CrashStage;
    use super::*;

    fn crash(exit_code: i64, lines: &[&str]) -> Crash {
        Crash {
            server_id: "s".into(),
            at_ms: 0,
            stage: CrashStage::Run,
            exit_code: Some(exit_code),
            oom_killed: false,
            uptime_seconds: 1,
            lines: lines.iter().map(|line| (*line).to_owned()).collect(),
            error: String::new(),
        }
    }

    #[test]
    fn real_console_lines_name_the_reason() {
        let cases: [(Cause, &[&str]); 9] = [
            (
                Cause::OutOfMemory,
                &[
                    "[14:02:11] [Server thread/ERROR]: Encountered an unexpected exception",
                    "java.lang.OutOfMemoryError: Java heap space",
                ],
            ),
            (Cause::DiskFull, &["[ERROR]: Failed to save chunk 4,-7", "java.io.IOException: No space left on device"]),
            (
                Cause::Eula,
                &[
                    "[main/WARN]: Failed to load eula.txt",
                    "[main/INFO]: You need to agree to the EULA in order to run the server. Go to eula.txt for more info.",
                ],
            ),
            (
                Cause::PortInUse,
                &[
                    "[Server thread/WARN]: **** FAILED TO BIND TO PORT!",
                    "[Server thread/WARN]: The exception was: java.net.BindException: Address already in use",
                ],
            ),
            (Cause::MissingFile, &["Error: Unable to access jarfile server.jar"]),
            (Cause::MissingFile, &["/bin/bash: line 1: ./bedrock_server: No such file or directory"]),
            (
                Cause::Addon,
                &[
                    "[main/ERROR]: Incompatible mods found!",
                    "net.fabricmc.loader.impl.FormattedException: Some of your mods are incompatible with the game or each other!",
                ],
            ),
            (Cause::Addon, &["Mod sodium (sodium) has failed to load correctly"]),
            (Cause::Unknown, &["Segmentation fault (core dumped)"]),
        ];
        for (cause, lines) in cases {
            assert_eq!(diagnose(&crash(127, lines)).cause, cause, "{lines:?}");
        }
    }

    #[test]
    fn a_wrong_java_names_the_version_the_server_needs() {
        let lines = [
            (
                21,
                "Error: LinkageError occurred while loading main class org.bukkit.craftbukkit.Main \
                  java.lang.UnsupportedClassVersionError: org/bukkit/craftbukkit/Main has been compiled by a more recent \
                  version of the Java Runtime (class file version 65.0), this version of the Java Runtime only recognizes \
                  class file versions up to 61.0",
            ),
            (
                17,
                "Minecraft 1.19.4 requires running the server with Java 17 or above. Download Java 17 from adoptium.net",
            ),
        ];
        for (java, line) in lines {
            let found = diagnose(&crash(1, &[line]));
            assert_eq!((found.cause, found.java), (Cause::JavaVersion, Some(java)));
        }
    }

    #[test]
    fn what_the_kernel_and_the_agent_say_counts_too() {
        let killed =
            Crash { oom_killed: true, ..crash(137, &["[INFO]: Address already in use by a plugin, retrying"]) };
        assert_eq!(diagnose(&killed), Diagnosis { cause: Cause::OutOfMemory, evidence: None, java: None });
        let docker = "cannot start the server: driver failed programming external connectivity on endpoint demand-1: \
                      Bind for 0.0.0.0:25565 failed: port is already allocated";
        let refused = Crash { exit_code: None, error: docker.into(), ..crash(0, &[]) };
        assert_eq!(diagnose(&refused).cause, Cause::PortInUse);
    }
}
