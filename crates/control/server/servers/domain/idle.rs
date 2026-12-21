//! What happens to a server's machine when nobody plays: it sleeps, or it is released.

use voltrs::prelude::*;

/// The owner's choice for an idle server. `None` on a server means the default of `IdlePolicy::default_for`.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum IdlePolicy {
    /// The server stops and a cloud machine is stopped with it: a fast wake, but its disk is billed.
    Sleep,
    /// The server stops, is backed up and verified, and its cloud machine is deleted with its disk; the next
    /// start creates a machine and restores the backup. Nothing is billed in the cloud between sessions.
    Release,
}

impl IdlePolicy {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sleep => "sleep",
            Self::Release => "release",
        }
    }

    /// `None` for the default, stored as an empty text.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "sleep" => Some(Self::Sleep),
            "release" => Some(Self::Release),
            _ => None,
        }
    }

    /// The policy that applies: the owner's choice, else release for an automatic server that backs up and is
    /// not on an own machine, which costs nothing asleep and keeps the files for the next start.
    /// Release never applies without a backup target, since the machine would go with the only copy, nor to
    /// a server on a chosen machine, whose start does not place it again.
    pub fn effective(chosen: Option<Self>, auto_placed: bool, on_own_machine: bool, has_backup_target: bool) -> Self {
        match chosen {
            _ if !has_backup_target || !auto_placed => Self::Sleep,
            Some(policy) => policy,
            None if on_own_machine => Self::Sleep,
            None => Self::Release,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_is_the_default_only_for_automatic_servers_in_the_cloud_with_a_backup_target() {
        assert_eq!(IdlePolicy::effective(None, true, false, true), IdlePolicy::Release);
        assert_eq!(IdlePolicy::effective(None, true, true, true), IdlePolicy::Sleep);
        assert_eq!(IdlePolicy::effective(None, false, false, true), IdlePolicy::Sleep);
        assert_eq!(IdlePolicy::effective(None, true, false, false), IdlePolicy::Sleep);
        assert_eq!(IdlePolicy::effective(Some(IdlePolicy::Release), false, false, false), IdlePolicy::Sleep);
        assert_eq!(IdlePolicy::effective(Some(IdlePolicy::Sleep), true, false, true), IdlePolicy::Sleep);
        assert_eq!(IdlePolicy::effective(Some(IdlePolicy::Release), true, true, true), IdlePolicy::Release);
        assert_eq!(IdlePolicy::effective(Some(IdlePolicy::Release), false, false, true), IdlePolicy::Sleep);
    }
}
