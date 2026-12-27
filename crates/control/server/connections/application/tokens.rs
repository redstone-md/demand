//! Codes and refresh tokens exchanged for tokens, and tokens resolved to their account.

use voltrs::Result;

use super::pkce;
use super::refusal::Refusal;
use super::service::ConnectionService;
use crate::app::now;
use crate::auth::application::secrets::{digest, random_token};
use crate::connections::domain::{Grant, IssuedTokens, Scope};

/// Every access token starts with this, so it is told from a personal API token.
const TOKEN_PREFIX: &str = "dmd_oat_";
const REFRESH_PREFIX: &str = "dmd_ort_";
const ACCESS_TTL: i64 = 60 * 60;
/// An app that was not used for this long has to ask again.
pub(super) const REFRESH_TTL: i64 = 90 * 24 * 60 * 60;
/// How long a replaced refresh token still works: an answer lost on the way does not cost the connection.
const REUSE_GRACE: i64 = 60;
const TOUCH_EVERY: i64 = 60;

const SPENT: Refusal = Refusal::Invalid("invalid_grant", "the code or token is wrong, spent or expired");

pub struct ExchangeCode<'a> {
    pub code: &'a str,
    pub client_id: &'a str,
    pub redirect_uri: &'a str,
    pub verifier: &'a str,
    pub resource: Option<&'a str>,
}

/// Fresh tokens, shown to the app once.
#[derive(Debug)]
pub struct TokenPair {
    pub access: String,
    pub refresh: String,
    pub expires_in: i64,
    pub scope: Scope,
}

impl ConnectionService {
    /// Spends a one-time code. A code that comes twice, or with the wrong proof, ends the approval.
    pub async fn exchange(&self, input: ExchangeCode<'_>) -> Result<TokenPair, Refusal> {
        self.check_resource(input.resource)?;
        let grant = self.repository.by_code(&digest(input.code)).await?.ok_or(SPENT)?;
        let valid = grant.tokens.is_none()
            && grant.code_expires_at > now()
            && grant.client_id == input.client_id
            && grant.redirect_uri == input.redirect_uri
            && pkce::proves(input.verifier, &grant.code_challenge);
        if !valid {
            self.repository.delete(&grant.user_id, &grant.id).await?;
            return Err(SPENT);
        }
        let pair = self.issue(&grant, &random_token(), None).await?;
        self.repository.delete_older(&grant).await?;
        Ok(pair)
    }

    /// Exchanges a refresh token for a new pair; the old one stops working. An older token of the connection was
    /// copied, whoever sends it, so the connection ends.
    pub async fn refresh(&self, token: &str, client_id: &str, resource: Option<&str>) -> Result<TokenPair, Refusal> {
        self.check_resource(resource)?;
        let hash = digest(token);
        let (family, _) = token.strip_prefix(REFRESH_PREFIX).and_then(|rest| rest.split_once('_')).ok_or(SPENT)?;
        let grant = self.repository.by_family(&digest(family)).await?.ok_or(SPENT)?;
        let Some(held) = grant.tokens.clone().filter(|_| grant.client_id == client_id) else { return Err(SPENT) };
        let at = now();
        if held.refresh_expires_at <= at {
            return Err(SPENT);
        }
        let just_replaced = held.replaced_hash.as_ref() == Some(&hash) && at - held.issued_at <= REUSE_GRACE;
        if held.refresh_hash != hash && !just_replaced {
            self.repository.delete(&grant.user_id, &grant.id).await?;
            return Err(SPENT);
        }
        self.issue(&grant, family, Some(held.refresh_hash)).await
    }

    async fn issue(&self, grant: &Grant, family: &str, current: Option<String>) -> Result<TokenPair, Refusal> {
        let access = format!("{TOKEN_PREFIX}{}", random_token());
        let refresh = format!("{REFRESH_PREFIX}{family}_{}", random_token());
        let at = now();
        let tokens = IssuedTokens {
            access_hash: digest(&access),
            access_expires_at: at + ACCESS_TTL,
            refresh_hash: digest(&refresh),
            refresh_expires_at: at + REFRESH_TTL,
            family_hash: digest(family),
            replaced_hash: current.clone(),
            issued_at: at,
        };
        if !self.repository.set_tokens(&grant.id, current.as_deref(), &tokens).await? {
            return Err(SPENT);
        }
        Ok(TokenPair { access, refresh, expires_in: ACCESS_TTL, scope: grant.scope })
    }

    /// The account and access of a bearer token in an `Authorization` header; `None` for anything else.
    pub async fn resolve(&self, authorization: &str) -> Result<Option<(String, Scope)>> {
        let Some(secret) = bearer(authorization) else { return Ok(None) };
        let Some(grant) = self.repository.by_access(&digest(secret)).await? else { return Ok(None) };
        let at = now();
        if grant.tokens.is_none_or(|tokens| tokens.access_expires_at <= at) {
            return Ok(None);
        }
        if grant.last_used_at.is_none_or(|last| at - last >= TOUCH_EVERY) {
            self.repository.touch(&grant.id, at).await?;
        }
        Ok(Some((grant.user_id, grant.scope)))
    }
}

fn bearer(authorization: &str) -> Option<&str> {
    let (scheme, secret) = authorization.trim().split_once(' ')?;
    let secret = secret.trim();
    (scheme.eq_ignore_ascii_case("bearer") && secret.starts_with(TOKEN_PREFIX)).then_some(secret)
}
