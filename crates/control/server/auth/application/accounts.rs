use std::sync::Arc;

use voltrs::{Error, Result};

use super::recovery::RecoveryService;
use super::secrets::{hash_password, verify_password};
use super::validation::{Validator, normalize_email};
use crate::app::now;
use crate::auth::domain::{Founder, Registration, Role, User, UserPage};
use crate::auth::infrastructure::Repositories;
use crate::mail::Lang;

/// Why sign-up is refused while the instance takes only invited people.
pub const INVITE_ONLY: &str = "This Demand is invite-only. Ask its owner for an invite link.";

/// Why nobody may sign up before the instance is set up.
pub const NOT_SET_UP: &str = "This Demand is not set up yet. Open the setup link from the installer or the log.";

/// A new account; without a password it signs in through OAuth only.
pub struct NewAccount<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub verified: bool,
    pub image: Option<String>,
    pub password: Option<String>,
}

/// Registration, password sign-in, profile changes and account removal.
pub struct AccountService {
    repos: Arc<Repositories>,
    recovery: Arc<RecoveryService>,
}

impl AccountService {
    pub fn new(repos: Arc<Repositories>, recovery: Arc<RecoveryService>) -> Self {
        Self { repos, recovery }
    }

    /// The account with this id, for work Demand does on the owner's behalf, such as an automatic start.
    pub async fn find(&self, id: &str) -> Result<Option<User>> {
        self.repos.users.by_id(id).await
    }

    /// Creates an account and emails a verification link in `lang`, on an instance open to everyone.
    pub async fn register(&self, name: &str, email: &str, password: String, lang: Lang) -> Result<User> {
        if !self.may_register().await? {
            return Err(Error::forbidden(INVITE_ONLY));
        }
        let email = normalize_email(email);
        Validator::default().name(name).email(&email).password("password", &password).check()?;
        let account =
            NewAccount { name: name.trim(), email: &email, verified: false, image: None, password: Some(password) };
        let user = self.create(account).await?;
        self.recovery.send_verification(&user, lang).await?;
        Ok(user)
    }

    /// Creates the first account, the admin, with a password. Its address needs no confirmation: the founder runs the
    /// instance, and a new one has no mail server yet.
    pub async fn register_founder(&self, founder: Founder, name: &str, email: &str, password: String) -> Result<User> {
        let email = normalize_email(email);
        Validator::default().name(name).email(&email).password("password", &password).check()?;
        let account =
            NewAccount { name: name.trim(), email: &email, verified: true, image: None, password: Some(password) };
        self.found(founder, account).await
    }

    /// Creates the account of someone who opened an invite: the link reached `email`, so it is verified.
    pub async fn register_invited(&self, name: &str, email: &str, password: String) -> Result<User> {
        Validator::default().name(name).password("password", &password).check()?;
        let email = normalize_email(email);
        let account =
            NewAccount { name: name.trim(), email: &email, verified: true, image: None, password: Some(password) };
        self.create(account).await
    }

    /// Whether someone without an invite may create an account now.
    pub async fn may_register(&self) -> Result<bool> {
        Ok(self.registration().await? == Registration::Open && self.repos.users.count().await? > 0)
    }

    pub async fn registration(&self) -> Result<Registration> {
        self.repos.settings.registration().await
    }

    pub async fn set_registration(&self, registration: Registration) -> Result<()> {
        self.repos.settings.set_registration(registration).await
    }

    /// The account created first, which set the instance up.
    pub async fn first(&self) -> Result<Option<User>> {
        self.repos.users.first().await
    }

    pub async fn by_id(&self, id: &str) -> Result<Option<User>> {
        self.repos.users.by_id(id).await
    }

    pub async fn by_email(&self, email: &str) -> Result<Option<User>> {
        self.repos.users.by_email(&normalize_email(email)).await
    }

    /// Creates a member; shared with OAuth sign-up. Refused before the first account, which only a founder makes.
    pub async fn create(&self, account: NewAccount<'_>) -> Result<User> {
        if self.repos.users.count().await? == 0 {
            return Err(Error::forbidden(NOT_SET_UP));
        }
        self.insert(account, Role::Member).await
    }

    /// Creates the first account, which is the admin.
    pub async fn found(&self, _: Founder, account: NewAccount<'_>) -> Result<User> {
        if self.repos.users.count().await? > 0 {
            return Err(Error::forbidden(INVITE_ONLY));
        }
        self.insert(account, Role::Admin).await
    }

    async fn insert(&self, account: NewAccount<'_>, role: Role) -> Result<User> {
        let password_hash = match account.password {
            Some(password) => Some(hash_password(password).await?),
            None => None,
        };
        let user = User {
            id: uuid::Uuid::now_v7().to_string(),
            name: account.name.to_owned(),
            email: account.email.to_owned(),
            email_verified: account.verified,
            image: account.image,
            role,
            created_at: now(),
        };
        self.repos.users.create(&user, password_hash.as_deref()).await.map_err(|error| {
            if error.status() == voltrs::StatusCode::CONFLICT {
                Error::validation([("email", "An account with this email already exists")])
            } else {
                error
            }
        })?;
        Ok(user)
    }

    /// The user when the password matches. Unknown emails still pay for a hash, so timing does not reveal
    /// which emails have accounts.
    pub async fn authenticate(&self, email: &str, password: String) -> Result<Option<User>> {
        let user = self.repos.users.by_email(&normalize_email(email)).await?;
        let stored = match &user {
            Some(user) => self.repos.users.password_hash(&user.id).await?,
            None => None,
        };
        let hash = match stored {
            Some(hash) => hash,
            None => hash_password(String::new()).await?,
        };
        let matches = verify_password(password, hash).await?;
        Ok(user.filter(|_| matches))
    }

    pub async fn has_password(&self, user: &User) -> Result<bool> {
        Ok(self.repos.users.password_hash(&user.id).await?.is_some())
    }

    pub async fn update_profile(&self, user: &User, name: &str, image: Option<&str>) -> Result<()> {
        Validator::default().name(name).check()?;
        let image = image.map(str::trim).filter(|url| !url.is_empty());
        if image.is_some_and(|url| !url.starts_with("https://") || url.len() > 500) {
            return Err(Error::validation([("image", "Use an https:// image URL")]));
        }
        self.repos.users.update_profile(&user.id, name.trim(), image).await
    }

    /// Sets a new password; the current one is required when the account has one.
    pub async fn change_password(&self, user: &User, current: Option<String>, new: String) -> Result<()> {
        Validator::default().password("newPassword", &new).check()?;
        if let Some(hash) = self.repos.users.password_hash(&user.id).await? {
            let current = current.unwrap_or_default();
            if !verify_password(current, hash).await? {
                return Err(Error::validation([("currentPassword", "This is not your current password")]));
            }
        }
        let hash = hash_password(new).await?;
        self.repos.users.set_password(&user.id, Some(&hash)).await
    }

    /// Removes the user with everything that belongs to it.
    pub async fn delete(&self, user_id: &str) -> Result<()> {
        self.repos.sessions.revoke_all(user_id, None).await?;
        self.repos.accounts.delete_for_user(user_id).await?;
        self.repos.tokens.delete_for_user(user_id).await?;
        self.repos.api_tokens.delete_for_user(user_id).await?;
        self.repos.users.delete(user_id).await
    }

    pub async fn list(&self, query: &str, page: u64, per_page: u64) -> Result<UserPage> {
        self.repos.users.list(query.trim(), page.saturating_sub(1) * per_page, per_page).await
    }

    pub async fn count(&self) -> Result<u64> {
        self.repos.users.count().await
    }

    /// Admins cannot demote or delete themselves, so the app always keeps one.
    pub async fn set_role(&self, admin: &User, user_id: &str, role: Role) -> Result<()> {
        if admin.id == user_id {
            return Err(Error::bad_request("you cannot change your own role"));
        }
        self.repos.users.set_role(user_id, role).await
    }
}
