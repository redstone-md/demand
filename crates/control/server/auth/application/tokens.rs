//! Personal API tokens: created and revoked from a browser session, accepted as `Authorization: Bearer`.

use std::sync::Arc;

use voltrs::{Error, Result};

use super::secrets::{digest, random_token};
use crate::app::now;
use crate::auth::domain::{ApiToken, User};
use crate::auth::infrastructure::Repositories;

/// Every token starts with this, so a leaked one is easy to recognise in logs and secret scanners.
const TOKEN_PREFIX: &str = "dmd_pat_";
/// A token's last use is written at most this often, in seconds, so busy agents cost no extra writes.
const TOUCH_EVERY: i64 = 60;
const MAX_NAME: usize = 80;
const MAX_TOKENS: usize = 50;

/// Issues, lists, revokes and resolves API tokens.
pub struct ApiTokenService {
    repos: Arc<Repositories>,
}

impl ApiTokenService {
    pub fn new(repos: Arc<Repositories>) -> Self {
        Self { repos }
    }

    /// Creates a token for `user` and returns it with its secret, which is never shown again.
    pub async fn create(&self, user: &User, name: &str) -> Result<(ApiToken, String)> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(Error::validation([("name", "Give the token a name of up to 80 characters")]));
        }
        if self.repos.api_tokens.for_user(&user.id).await?.len() >= MAX_TOKENS {
            return Err(Error::validation([("name", "Revoke a token first: an account holds at most 50")]));
        }
        let secret = format!("{TOKEN_PREFIX}{}", random_token());
        let token = ApiToken {
            id: uuid::Uuid::now_v7().to_string(),
            user_id: user.id.clone(),
            name: name.to_owned(),
            hint: secret[secret.len() - 4..].to_owned(),
            created_at: now(),
            last_used_at: None,
        };
        self.repos.api_tokens.create(&token, &digest(&secret)).await?;
        Ok((token, secret))
    }

    pub async fn list(&self, user: &User) -> Result<Vec<ApiToken>> {
        self.repos.api_tokens.for_user(&user.id).await
    }

    pub async fn revoke(&self, user: &User, id: &str) -> Result<()> {
        self.repos.api_tokens.delete(&user.id, id).await
    }

    /// The user an `Authorization` header's bearer token belongs to; `None` for anything else.
    pub async fn resolve(&self, authorization: &str) -> Result<Option<User>> {
        let Some(secret) = bearer(authorization) else { return Ok(None) };
        let Some(token) = self.repos.api_tokens.by_hash(&digest(secret)).await? else { return Ok(None) };
        let at = now();
        if token.last_used_at.is_none_or(|last| at - last >= TOUCH_EVERY) {
            self.repos.api_tokens.touch(&token.id, at).await?;
        }
        self.repos.users.by_id(&token.user_id).await
    }
}

/// The secret of `Bearer dmd_pat_…`; the scheme is case-insensitive, as RFC 9110 says.
fn bearer(authorization: &str) -> Option<&str> {
    let (scheme, secret) = authorization.trim().split_once(' ')?;
    let secret = secret.trim();
    (scheme.eq_ignore_ascii_case("bearer") && secret.starts_with(TOKEN_PREFIX)).then_some(secret)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{ApiTokenService, bearer};
    use crate::app::Services;
    use crate::auth::infrastructure::Repositories;
    use crate::cache::Cache;
    use crate::config::Config;
    use crate::db::Database;
    use crate::mail::Mailer;

    #[test]
    fn only_demand_bearer_tokens_are_read() {
        assert_eq!(bearer("Bearer dmd_pat_abc"), Some("dmd_pat_abc"));
        assert_eq!(bearer("bearer  dmd_pat_abc "), Some("dmd_pat_abc"));
        assert_eq!(bearer("Basic dmd_pat_abc"), None);
        assert_eq!(bearer("Bearer ghp_abc"), None);
    }

    #[tokio::test]
    async fn a_token_signs_its_owner_in_until_it_is_revoked() {
        let path = std::env::temp_dir().join(format!("demand-tokens-{}.db", uuid::Uuid::new_v4().simple()));
        let db = Database::connect(&format!("sqlite://{}?mode=rwc", path.display())).await.unwrap();
        db.prepare().await.unwrap();
        let config = Config::from_env().unwrap();
        let mailer = Mailer::new(&config).unwrap();
        let services = Services { config, db, cache: Cache::connect(None).await.unwrap(), mailer };
        let accounts = crate::auth::accounts(&services);
        let tokens = ApiTokenService::new(Arc::new(Repositories::new(&services)));
        let user = accounts
            .register_founder(crate::auth::domain::Founder::proven(), "Ada", "ada@example.com", "correct horse".into())
            .await
            .unwrap();

        let (token, secret) = tokens.create(&user, "CI").await.unwrap();
        assert!(secret.ends_with(&token.hint));
        let header = format!("Bearer {secret}");
        assert_eq!(tokens.resolve(&header).await.unwrap().map(|found| found.id), Some(user.id.clone()));
        assert!(tokens.list(&user).await.unwrap()[0].last_used_at.is_some());

        tokens.revoke(&user, &token.id).await.unwrap();
        assert!(tokens.resolve(&header).await.unwrap().is_none());

        let (_, kept) = tokens.create(&user, "agent").await.unwrap();
        accounts.delete(&user.id).await.unwrap();
        assert!(tokens.resolve(&format!("Bearer {kept}")).await.unwrap().is_none());
        let _ = std::fs::remove_file(&path);
    }
}
