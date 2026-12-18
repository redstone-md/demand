//! What a member may do with an owner's resources, and the presets owners pick from.

use voltrs::prelude::*;

/// One thing a grant allows. Server capabilities apply to the servers in the grant's scope; the others
/// apply to everything of that kind the owner has.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Capability {
    /// Status, player count and address.
    #[serde(rename = "server.view")]
    ServerView,
    /// Start, stop and kill.
    #[serde(rename = "server.power")]
    ServerPower,
    /// Read the console and send commands.
    #[serde(rename = "server.console")]
    ServerConsole,
    /// The file manager and plugins.
    #[serde(rename = "server.files")]
    ServerFiles,
    /// Variables, egg, placement, bridge, domain, idle policy and game properties.
    #[serde(rename = "server.settings")]
    ServerSettings,
    /// List, take and restore backups.
    #[serde(rename = "server.backups")]
    ServerBackups,
    #[serde(rename = "server.create_delete")]
    ServerCreateDelete,
    #[serde(rename = "machines.manage")]
    MachinesManage,
    /// Cloud keys and budgets.
    #[serde(rename = "clouds.manage")]
    CloudsManage,
    #[serde(rename = "storage.manage")]
    StorageManage,
    #[serde(rename = "domains.manage")]
    DomainsManage,
    #[serde(rename = "members.manage")]
    MembersManage,
}

impl Capability {
    pub const ALL: [Capability; 12] = [
        Self::ServerView,
        Self::ServerPower,
        Self::ServerConsole,
        Self::ServerFiles,
        Self::ServerSettings,
        Self::ServerBackups,
        Self::ServerCreateDelete,
        Self::MachinesManage,
        Self::CloudsManage,
        Self::StorageManage,
        Self::DomainsManage,
        Self::MembersManage,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ServerView => "server.view",
            Self::ServerPower => "server.power",
            Self::ServerConsole => "server.console",
            Self::ServerFiles => "server.files",
            Self::ServerSettings => "server.settings",
            Self::ServerBackups => "server.backups",
            Self::ServerCreateDelete => "server.create_delete",
            Self::MachinesManage => "machines.manage",
            Self::CloudsManage => "clouds.manage",
            Self::StorageManage => "storage.manage",
            Self::DomainsManage => "domains.manage",
            Self::MembersManage => "members.manage",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|capability| capability.as_str() == value)
    }

    /// Whether the capability is about servers, and so limited by the grant's server scope.
    pub fn is_server(self) -> bool {
        self.as_str().starts_with("server.")
    }
}

/// A named set of capabilities; `Custom` keeps the ones the owner ticked.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Preset {
    Player,
    Operator,
    Admin,
    /// Everything except managing other co-owners and owners.
    CoOwner,
    /// The same rights as the account that owns the resources, instance admin included when it is one.
    Owner,
    Custom,
}

impl Preset {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Operator => "operator",
            Self::Admin => "admin",
            Self::CoOwner => "co-owner",
            Self::Owner => "owner",
            Self::Custom => "custom",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        [Self::Player, Self::Operator, Self::Admin, Self::CoOwner, Self::Owner, Self::Custom]
            .into_iter()
            .find(|preset| preset.as_str() == value)
    }

    /// The preset's capabilities; `None` for `Custom`, whose list is stored with the grant.
    pub fn capabilities(self) -> Option<Vec<Capability>> {
        use Capability::*;
        Some(match self {
            Self::Player => vec![ServerView, ServerPower],
            Self::Operator => vec![ServerView, ServerPower, ServerConsole, ServerFiles, ServerBackups],
            Self::Admin => Capability::ALL.into_iter().filter(|c| c.is_server()).collect(),
            Self::CoOwner | Self::Owner => Capability::ALL.to_vec(),
            Self::Custom => return None,
        })
    }

    /// Presets that reach the owner's whole team, so only owners may hand them out or change them.
    pub fn is_ownership(self) -> bool {
        matches!(self, Self::CoOwner | Self::Owner)
    }
}
