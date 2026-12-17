//! Sealing of cloud secrets with the instance master key (AES-256-GCM). A sealed value is the base64 of a
//! random 96-bit nonce followed by the ciphertext, so the same secret never seals to the same text twice.

use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Nonce};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use voltrs::{Error, Result};

const NONCE_BYTES: usize = 12;

pub struct Sealer {
    cipher: Aes256Gcm,
}

impl Sealer {
    /// The key in `MASTER_KEY` (base64 of 32 bytes), or else the one in `file`, created on first use.
    pub fn load(master_key: Option<&str>, file: &Path) -> Result<Self> {
        let encoded = match master_key {
            Some(key) => key.trim().to_owned(),
            None => read_or_create(file)?,
        };
        let key = STANDARD.decode(encoded).map_err(|_| Error::internal("MASTER_KEY must be base64"))?;
        if key.len() != 32 {
            return Err(Error::internal("MASTER_KEY must be 32 bytes"));
        }
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| Error::internal("MASTER_KEY must be 32 bytes"))?;
        Ok(Self { cipher })
    }

    pub fn seal(&self, plain: &str) -> Result<String> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let sealed = self.cipher.encrypt(&nonce, plain.as_bytes()).map_err(|_| Error::internal("cannot seal"))?;
        Ok(STANDARD.encode([&nonce[..], &sealed].concat()))
    }

    pub fn open(&self, sealed: &str) -> Result<String> {
        let broken = || Error::internal("a stored secret cannot be opened: was MASTER_KEY changed?");
        let bytes = STANDARD.decode(sealed).map_err(|_| broken())?;
        if bytes.len() <= NONCE_BYTES {
            return Err(broken());
        }
        let (nonce, sealed) = bytes.split_at(NONCE_BYTES);
        let nonce: [u8; NONCE_BYTES] = nonce.try_into().map_err(|_| broken())?;
        let plain = self.cipher.decrypt(&Nonce::from(nonce), sealed).map_err(|_| broken())?;
        String::from_utf8(plain).map_err(|_| broken())
    }
}

/// Self-hosted instances without `MASTER_KEY` keep the key in a file only the owner of the process reads.
fn read_or_create(file: &Path) -> Result<String> {
    if let Ok(key) = std::fs::read_to_string(file) {
        return Ok(key.trim().to_owned());
    }
    let key = STANDARD.encode(Aes256Gcm::generate_key(OsRng));
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| Error::internal(format!("cannot create {parent:?}: {error}")))?;
    }
    write_private(file, &key).map_err(|error| Error::internal(format!("cannot write {file:?}: {error}")))?;
    Ok(key)
}

#[cfg(unix)]
fn write_private(file: &Path, key: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(file)?.write_all(key.as_bytes())
}

#[cfg(not(unix))]
fn write_private(file: &Path, key: &str) -> std::io::Result<()> {
    std::fs::write(file, key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sealed_secret_opens_only_with_its_key() {
        let file = std::env::temp_dir().join(format!("demand-master-{}.key", std::process::id()));
        let sealer = Sealer::load(None, &file).unwrap();
        let sealed = sealer.seal("secret").unwrap();
        assert_ne!(sealed, sealer.seal("secret").unwrap());
        assert_eq!(Sealer::load(None, &file).unwrap().open(&sealed).unwrap(), "secret");
        let other = Sealer::load(Some(&STANDARD.encode([7u8; 32])), &file).unwrap();
        assert!(other.open(&sealed).is_err());
        std::fs::remove_file(file).unwrap();
    }
}
