//! The egg as Demand uses it, whatever file format it came from.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use uuid::Uuid;

/// Egg file formats, from `meta.version`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    /// Pterodactyl before 1.0, JSON; the runtime images are a plain list.
    PtdlV1,
    /// Pterodactyl, JSON.
    PtdlV2,
    /// Pelican, JSON.
    PlcnV1,
    /// Pelican, JSON.
    PlcnV2,
    /// Pelican, JSON or YAML; several named start commands.
    PlcnV3,
}

impl Format {
    pub(crate) fn from_version(version: &str) -> Option<Self> {
        match version {
            "PTDL_v1" => Some(Self::PtdlV1),
            "PTDL_v2" => Some(Self::PtdlV2),
            "PLCN_v1" => Some(Self::PlcnV1),
            "PLCN_v2" => Some(Self::PlcnV2),
            "PLCN_v3" => Some(Self::PlcnV3),
            _ => None,
        }
    }
}

/// A game or voice server definition: images, start command, variables, config patches and installer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Egg {
    /// The egg's own UUID, or one derived from its source (see [`crate::identity`]).
    pub id: Uuid,
    pub format: Format,
    pub name: String,
    pub author: String,
    pub description: String,
    /// Where updates of this egg are published.
    pub update_url: Option<String>,
    pub tags: Vec<String>,
    /// Panel features such as `eula`, `java_version`, `pid_limit`, `steam_disk_space`.
    pub features: Vec<String>,
    /// Runtime images; the first is the default.
    pub images: Vec<Image>,
    /// Runs this egg's x86 programs on an ARM machine; the owner does not choose it.
    pub arm_image: Option<String>,
    /// Start commands; the first is the default. Older formats have exactly one, labelled `Default`.
    pub startup: Vec<StartupCommand>,
    pub variables: Vec<Variable>,
    /// Files patched before every start.
    pub files: Vec<ConfigFile>,
    /// Console lines that mark the server as online; any one matches.
    pub done: Vec<String>,
    pub stop: Stop,
    pub install: Option<Install>,
    /// Paths the file manager refuses to open.
    pub file_denylist: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Image {
    pub label: String,
    pub reference: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartupCommand {
    pub label: String,
    pub command: String,
}

/// An environment variable the owner may see or set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
    pub description: String,
    pub env: String,
    pub default: String,
    pub viewable: bool,
    pub editable: bool,
    /// Laravel validation rules, one per entry: `required`, `max:20`, `in:a,b`.
    pub rules: Vec<String>,
    pub sort: Option<i64>,
}

/// A file the agent patches before start.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConfigFile {
    pub path: String,
    pub parser: Parser,
    /// Keys (dotted paths, or line prefixes for `file`) mapped to the values to write.
    pub find: Map<String, Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Parser {
    Properties,
    Yaml,
    Json,
    Ini,
    Xml,
    /// Plain text: lines starting with a key are replaced.
    File,
}

impl Parser {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "properties" => Some(Self::Properties),
            "yaml" | "yml" => Some(Self::Yaml),
            "json" => Some(Self::Json),
            "ini" => Some(Self::Ini),
            "xml" => Some(Self::Xml),
            "file" => Some(Self::File),
            _ => None,
        }
    }
}

/// How the server is asked to stop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stop {
    /// Written to the console, such as `stop` or `quit`.
    Command(String),
    Signal(StopSignal),
}

/// Signals Wings accepts after `^`; anything else falls back to `Kill`, as in Wings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StopSignal {
    Interrupt,
    Terminate,
    Abort,
    Kill,
}

impl Stop {
    pub(crate) fn parse(value: &str) -> Self {
        match value.strip_prefix('^') {
            Some(signal) => Self::Signal(match signal.to_ascii_uppercase().as_str() {
                "C" | "SIGINT" => StopSignal::Interrupt,
                "SIGTERM" => StopSignal::Terminate,
                "SIGABRT" => StopSignal::Abort,
                _ => StopSignal::Kill,
            }),
            None => Self::Command(value.to_owned()),
        }
    }
}

/// The installer: a script run once in its own container, with the server data at `/mnt/server`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Install {
    pub image: String,
    pub entrypoint: String,
    pub script: String,
}
