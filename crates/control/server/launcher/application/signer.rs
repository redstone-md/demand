//! The key that vouches for skins: games show only those signed with the key their login server names.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use rand::rngs::SysRng;
use rsa::PrivateKey;
use rsa::pkcs8::{DecodePrivateKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use sha1::Sha1;
use voltrs::{Error, Result};

/// Mojang uses 4096, with which each signature costs several times as much; games take any size.
const BITS: usize = 2048;

pub struct Signer {
    key: PrivateKey,
    /// The half that login servers name.
    pub public_pem: String,
}

impl Signer {
    /// A new key as PEM. Takes a second or two: call it off the async threads.
    pub fn create() -> Result<String> {
        let key = PrivateKey::new(&mut SysRng, BITS).map_err(broken)?;
        Ok(key.to_pkcs8_pem(LineEnding::LF).map_err(broken)?.to_string())
    }

    pub fn read(pem: &str) -> Result<Self> {
        let key = PrivateKey::from_pkcs8_pem(pem).map_err(broken)?;
        let public_pem = key.to_public_key().to_public_key_pem(LineEnding::LF).map_err(broken)?;
        Ok(Self { key, public_pem })
    }

    /// SHA1withRSA in base64, the one form games check.
    pub fn sign(&self, text: &str) -> Result<String> {
        let signature = self.key.pkcs1v15_sign_with_rng::<Sha1, _>(&mut SysRng, text.as_bytes());
        Ok(STANDARD.encode(signature.map_err(broken)?))
    }
}

fn broken(error: impl std::fmt::Display) -> Error {
    Error::internal(format!("the key of the launcher's login server: {error}"))
}
