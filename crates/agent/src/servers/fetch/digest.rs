//! The checksum a download must have.

use demand_protocol::v1::RemoteFile;
use sha1::Sha1;
use sha2::{Digest, Sha512};

/// The digest a download must have.
pub enum Expected {
    Sha512(String),
    Sha1(String),
}

pub enum Hasher {
    Sha512(Sha512),
    Sha1(Sha1),
}

impl Expected {
    pub fn of(request: &RemoteFile) -> Result<Self, String> {
        let hex = |value: &str, len: usize| value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit());
        if hex(&request.sha512, 128) {
            Ok(Self::Sha512(request.sha512.to_ascii_lowercase()))
        } else if hex(&request.sha1, 40) {
            Ok(Self::Sha1(request.sha1.to_ascii_lowercase()))
        } else {
            Err("The download has no valid checksum.".into())
        }
    }

    pub fn hasher(&self) -> Hasher {
        match self {
            Self::Sha512(_) => Hasher::Sha512(Sha512::new()),
            Self::Sha1(_) => Hasher::Sha1(Sha1::new()),
        }
    }

    pub fn matches(&self, hasher: Hasher) -> bool {
        match (self, hasher) {
            (Self::Sha512(want), Hasher::Sha512(hasher)) => hex::encode(hasher.finalize()) == *want,
            (Self::Sha1(want), Hasher::Sha1(hasher)) => hex::encode(hasher.finalize()) == *want,
            _ => false,
        }
    }
}

impl Hasher {
    pub fn update(&mut self, data: &[u8]) {
        match self {
            Self::Sha512(hasher) => hasher.update(data),
            Self::Sha1(hasher) => hasher.update(data),
        }
    }
}
