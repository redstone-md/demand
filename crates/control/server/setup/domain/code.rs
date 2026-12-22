//! The one-time setup code: short enough to type from a log, long enough not to be guessed.

use std::fmt;

use aes_gcm::aead::OsRng;
use aes_gcm::aead::rand_core::RngCore;

/// Without the letters and digits that look alike.
const ALPHABET: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
const LENGTH: usize = 16;
const GROUP: usize = 4;

/// 80 random bits as sixteen characters, shown in groups of four.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SetupCode(String);

impl SetupCode {
    pub fn random() -> Self {
        let mut bytes = [0u8; LENGTH];
        OsRng.fill_bytes(&mut bytes);
        Self(bytes.iter().map(|byte| ALPHABET[usize::from(byte % 32)] as char).collect())
    }

    /// Reads a code the way people type it: any case, with or without the dashes.
    pub fn parse(text: &str) -> Option<Self> {
        let code: String =
            text.chars().filter(|c| !c.is_whitespace() && *c != '-').map(|c| c.to_ascii_uppercase()).collect();
        (code.len() == LENGTH && code.bytes().all(|byte| ALPHABET.contains(&byte))).then_some(Self(code))
    }

    /// Compares without telling by its time how much of a guess was right.
    pub fn matches(&self, other: &Self) -> bool {
        self.0.bytes().zip(other.0.bytes()).fold(0, |differs, (a, b)| differs | (a ^ b)) == 0
    }
}

impl fmt::Display for SetupCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, c) in self.0.chars().enumerate() {
            if index > 0 && index % GROUP == 0 {
                f.write_str("-")?;
            }
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::SetupCode;

    #[test]
    fn a_code_is_read_back_the_way_people_type_it() {
        let code = SetupCode::random();
        let shown = code.to_string();
        assert_eq!(shown.len(), 19);
        assert!(SetupCode::parse(&format!(" {} ", shown.to_lowercase().replace('-', " "))).unwrap().matches(&code));
        assert!(!SetupCode::random().matches(&code));
        for wrong in ["", "ABCD-EFGH", "ABCD-EFGH-JKLM-NPQ0", "ABCD-EFGH-JKLM-NPQR-S"] {
            assert!(SetupCode::parse(wrong).is_none(), "{wrong}");
        }
    }
}
