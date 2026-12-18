//! Finishing a connection by hand. A built-in desktop client may only redirect to a loopback address, which
//! does not load on the owner's computer; the owner copies that address from the address bar and pastes it
//! into the Storage page, and this action reads the provider's answer from it.

use voltrs::prelude::*;

use super::routes::{finish, forget, pending};
use crate::auth::presentation::guards::signed_in;

/// What the provider answered: from the callback's query, or from a pasted address.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Consent {
    pub state: Option<String>,
    pub code: Option<String>,
    /// Set when the owner refused, such as `access_denied`.
    pub error: Option<String>,
    /// Only the code was pasted, so there is no state to compare.
    pub bare: bool,
}

impl Consent {
    pub fn from_query(ctx: &Ctx) -> Self {
        Self {
            state: ctx.query_param("state"),
            code: ctx.query_param("code"),
            error: ctx.query_param("error"),
            bare: false,
        }
    }

    /// Reads a pasted address, with or without its scheme, or a bare code. `None` when it holds neither a code
    /// nor an error.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        if text.is_empty() || text.contains(char::is_whitespace) {
            return None;
        }
        let query = match text.split_once('?') {
            Some((_, query)) => query,
            None if text.contains('=') => text,
            // A bare code, still percent-encoded when copied out of an address.
            None => {
                let code = url::form_urlencoded::parse(format!("code={text}").as_bytes()).next()?.1.into_owned();
                return Some(Self { code: Some(code), bare: true, ..Self::default() });
            }
        };
        let query = query.split('#').next().unwrap_or_default();
        let mut consent = Self::default();
        for (name, value) in url::form_urlencoded::parse(query.as_bytes()) {
            let slot = match name.as_ref() {
                "state" => &mut consent.state,
                "code" => &mut consent.code,
                "error" => &mut consent.error,
                _ => continue,
            };
            *slot = Some(value.into_owned()).filter(|value| !value.is_empty());
        }
        (consent.code.is_some() || consent.error.is_some()).then_some(consent)
    }
}

/// Why a connection did not finish. The codes are what the Storage page translates.
#[derive(Debug)]
pub enum Problem {
    /// No connection in progress in this browser: it expired, or was started elsewhere.
    Expired,
    /// The connection was started by another account.
    OtherAccount,
    /// The answer belongs to another attempt.
    Mismatch,
    /// The owner refused on the provider's page.
    Cancelled,
    /// The pasted text holds no code.
    Malformed,
    /// Exchanging the code or storing the drive failed.
    Other(Error),
}

impl Problem {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::OtherAccount => "otherAccount",
            Self::Mismatch => "mismatch",
            Self::Cancelled => "cancelled",
            Self::Malformed => "malformed",
            Self::Other(_) => "other",
        }
    }

    /// In English, for the callback's redirect.
    pub fn message(&self) -> String {
        match self {
            Self::Expired => "The connection took too long or was started elsewhere. Try again.".into(),
            Self::OtherAccount => "The connection was started by another account. Try again.".into(),
            Self::Mismatch => "The answer belongs to another connection attempt. Try again.".into(),
            Self::Cancelled => "The connection was cancelled.".into(),
            Self::Malformed => "The address holds no authorization code.".into(),
            Self::Other(error) => error.message().to_owned(),
        }
    }
}

#[model]
pub struct FinishDrive {
    /// The drive, such as `gdrive`.
    pub drive: String,
    /// The address the provider redirected to, or just its code.
    pub url: String,
    /// The account the form was opened for, when the page offered a choice.
    pub owner: Option<String>,
}

#[model]
pub struct DriveConnected {
    pub name: String,
}

/// Finishes the connection in progress with a pasted address. The pending cookie stays while the paste can
/// still be corrected, and goes on success or a cancellation from this attempt.
#[action(guard = signed_in)]
async fn finish_drive(ctx: Ctx, input: FinishDrive) -> Result<DriveConnected> {
    let invalid = |problem: Problem| Error::validation([("url", problem.code())]);
    let consent = Consent::parse(&input.url).ok_or_else(|| invalid(Problem::Malformed))?;
    let outcome =
        finish(&ctx, pending(&ctx), &input.drive, input.owner.as_deref().filter(|owner| !owner.is_empty()), consent)
            .await;
    match outcome {
        Ok(name) => {
            forget(&ctx);
            Ok(DriveConnected { name })
        }
        // A code the provider refused may just be a bad paste: the attempt stays open for a corrected one.
        Err(Problem::Other(error)) => Err(error),
        Err(problem @ Problem::Cancelled) => {
            forget(&ctx);
            Err(invalid(problem))
        }
        Err(problem) => Err(invalid(problem)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_address_gives_its_state_and_code() {
        let full = "http://127.0.0.1:47913/storage/oauth/gdrive/callback?state=s1&code=4%2F0Ab&scope=x#frag";
        let consent = Consent::parse(full).unwrap();
        assert_eq!(
            (consent.state.as_deref(), consent.code.as_deref(), consent.bare),
            (Some("s1"), Some("4/0Ab"), false)
        );
        // Browsers may hide the scheme.
        let short = Consent::parse("  127.0.0.1:47913/storage/oauth/gdrive/callback?code=c&state=s1 ").unwrap();
        assert_eq!(short.state.as_deref(), Some("s1"));
    }

    #[test]
    fn a_bare_code_is_taken_without_a_state() {
        let consent = Consent::parse("4%2F0AbCd").unwrap();
        assert_eq!(consent, Consent { code: Some("4/0AbCd".into()), bare: true, ..Consent::default() });
    }

    #[test]
    fn a_refusal_and_junk_are_told_apart() {
        let refused = Consent::parse("http://127.0.0.1:47913/cb?error=access_denied&state=s1").unwrap();
        assert_eq!((refused.error.as_deref(), refused.code), (Some("access_denied"), None));
        for junk in ["", "   ", "http://127.0.0.1/cb?state=s1", "two words"] {
            assert!(Consent::parse(junk).is_none(), "{junk}");
        }
    }
}
