//! The enrolment token the console shows and `demand-agent join` takes: `dmd1_<secret>_<authority>`.
//!
//! The secret proves the owner issued the token; the authority part is the SHA-256 of the gateway's CA
//! certificate, so the agent trusts the right gateway before it has ever talked to it.

use std::fmt;

const PREFIX: &str = "dmd1";

/// A parsed enrolment token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JoinToken {
    /// Random hex the gateway knows only by its hash.
    pub secret: String,
    /// SHA-256 of the CA certificate's DER, lowercase hex.
    pub authority_sha256: String,
}

impl JoinToken {
    /// Reads a token; `None` when it is not one.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.trim().split('_');
        let (prefix, secret, authority) = (parts.next()?, parts.next()?, parts.next()?);
        let hex = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_hexdigit());
        if !prefix.eq_ignore_ascii_case(PREFIX)
            || parts.next().is_some()
            || !hex(secret)
            || authority.len() != 64
            || !hex(authority)
        {
            return None;
        }
        // Issued tokens are lowercase; a token retyped in capitals must still hash to the stored digest.
        Some(Self { secret: secret.to_ascii_lowercase(), authority_sha256: authority.to_ascii_lowercase() })
    }
}

impl fmt::Display for JoinToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{PREFIX}_{}_{}", self.secret, self.authority_sha256)
    }
}
