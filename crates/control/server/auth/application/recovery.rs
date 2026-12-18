use std::sync::Arc;

use voltrs::{Error, Result};

use super::secrets::{digest, hash_password, random_token};
use super::validation::{Validator, normalize_email};
use crate::app::now;
use crate::auth::domain::{Token, TokenPurpose, User};
use crate::auth::infrastructure::Repositories;
use crate::mail::{Lang, Mailer, templates};

const VERIFY_TTL: i64 = 24 * 60 * 60;
const RESET_TTL: i64 = 60 * 60;

/// Email verification and password reset links.
pub struct RecoveryService {
    repos: Arc<Repositories>,
    mailer: Mailer,
    app_url: String,
}

impl RecoveryService {
    pub fn new(repos: Arc<Repositories>, mailer: Mailer, app_url: String) -> Self {
        Self { repos, mailer, app_url }
    }

    pub async fn send_verification(&self, user: &User, lang: Lang) -> Result<()> {
        let token = self.issue(user, TokenPurpose::VerifyEmail, VERIFY_TTL).await?;
        let link = format!("{}{}?token={token}", self.app_url, lang.page("/verify-email"));
        self.mailer.send(templates::verify_email(lang, &user.email, &user.name, &link)).await
    }

    /// Marks the email of the token's user as verified.
    pub async fn verify_email(&self, token: &str) -> Result<User> {
        let user = self.redeem(token, TokenPurpose::VerifyEmail).await?;
        self.repos.users.mark_verified(&user.id).await?;
        Ok(User { email_verified: true, ..user })
    }

    /// Emails a reset link if the address has an account; answers the same either way.
    pub async fn request_reset(&self, email: &str, lang: Lang) -> Result<()> {
        let Some(user) = self.repos.users.by_email(&normalize_email(email)).await? else { return Ok(()) };
        let token = self.issue(&user, TokenPurpose::ResetPassword, RESET_TTL).await?;
        let link = format!("{}{}?token={token}", self.app_url, lang.page("/reset-password"));
        self.mailer.send(templates::reset_password(lang, &user.email, &user.name, &link)).await
    }

    /// Sets the new password and signs out every device, since the old password may be known to someone else.
    pub async fn reset_password(&self, token: &str, password: String) -> Result<User> {
        Validator::default().password("password", &password).check()?;
        let user = self.redeem(token, TokenPurpose::ResetPassword).await?;
        let hash = hash_password(password).await?;
        self.repos.users.set_password(&user.id, Some(&hash)).await?;
        // Following the emailed link proves the address too.
        self.repos.users.mark_verified(&user.id).await?;
        self.repos.sessions.revoke_all(&user.id, None).await?;
        Ok(user)
    }

    async fn issue(&self, user: &User, purpose: TokenPurpose, ttl: i64) -> Result<String> {
        let token = random_token();
        let stored = Token { hash: digest(&token), user_id: user.id.clone(), purpose, expires_at: now() + ttl };
        self.repos.tokens.store(&stored).await?;
        Ok(token)
    }

    async fn redeem(&self, token: &str, purpose: TokenPurpose) -> Result<User> {
        let invalid = || Error::bad_request("This link is invalid or has expired");
        let stored = self.repos.tokens.take(&digest(token), purpose).await?.ok_or_else(invalid)?;
        if stored.expires_at <= now() {
            return Err(invalid());
        }
        self.repos.users.by_id(&stored.user_id).await?.ok_or_else(invalid)
    }
}
