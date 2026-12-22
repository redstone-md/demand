//! Which of Mojang's records, if any, tells how a player looks.

use uuid::{Uuid, Variant};

/// Servers in offline mode take nearly any name. Names longer than this belong to no player of any kind.
const MAX_NAME: usize = 64;

/// What Mojang is asked about.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Lookup {
    /// An account by its id.
    Account(Uuid),
    /// An account by its name, in lower case.
    Name(String),
}

pub fn valid_name(name: &str) -> bool {
    (1..=MAX_NAME).contains(&name.chars().count())
}

impl Lookup {
    /// An account's id (version 4) names the player even after a rename. A server in offline mode makes up ids
    /// (version 3), so there only the name can lead to an account. Bedrock players, whose ids start with zeros
    /// and names with a dot, have no Java skin.
    pub fn of(name: &str, id: Option<Uuid>) -> Option<Self> {
        if let Some(id) = id {
            if id.as_u64_pair().0 == 0 {
                return None;
            }
            if id.get_version_num() == 4 && id.get_variant() == Variant::RFC4122 {
                return Some(Self::Account(id));
            }
        }
        let java =
            (1..=16).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_');
        java.then(|| Self::Name(name.to_ascii_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_player_is_looked_up_by_what_leads_to_an_account() {
        let id = |text: &str| Some(Uuid::parse_str(text).unwrap());
        let account = id("97260e33700641168ec8c3570a32d366");
        assert_eq!(Lookup::of("old_name", account), account.map(Lookup::Account));
        let offline = id("8d1a5b53-6f0e-3d51-9b5c-2b8e7f6d1a11");
        assert_eq!(Lookup::of("W_zrd", offline), Some(Lookup::Name("w_zrd".into())));
        assert_eq!(Lookup::of("Steve", None), Some(Lookup::Name("steve".into())));
        assert_eq!(Lookup::of(".Steve", None), None);
        assert_eq!(Lookup::of("Steve", id("00000000-0000-0000-0009-01f3a2b4c5d6")), None);
        assert_eq!(Lookup::of("../x", None), None);
        assert!(valid_name("Вася 1") && !valid_name("") && !valid_name(&"x".repeat(65)));
    }
}
