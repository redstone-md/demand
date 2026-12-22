use voltrs::prelude::*;

/// Proof that the person at the browser may make the first account. Only `setup` gives it, for its one-time code:
/// that account becomes the admin, so it must not go to whoever finds a new instance first.
pub struct Founder(());

impl Founder {
    pub(crate) fn proven() -> Self {
        Self(())
    }
}

/// What an account may do.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Member,
    Admin,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Member => "member",
            Self::Admin => "admin",
        }
    }

    pub fn parse(value: &str) -> Self {
        if value == "admin" { Self::Admin } else { Self::Member }
    }
}

/// A registered account, as the app shows it. The password hash never leaves the repository.
#[model]
#[derive(Clone, Debug)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub image: Option<String>,
    pub role: Role,
    /// Unix seconds.
    pub created_at: i64,
}

/// One page of users for the admin list.
#[model]
pub struct UserPage {
    pub users: Vec<User>,
    pub total: u64,
}

/// A sign-in through an OAuth provider, tied to a user.
#[model]
#[derive(Clone, Debug)]
pub struct LinkedAccount {
    pub provider: String,
    pub provider_account_id: String,
    pub user_id: String,
    pub created_at: i64,
}

/// A signed-in device. `id` is the SHA-256 of the secret in the cookie, so a leaked table signs no one in.
#[model]
#[derive(Clone, Debug)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub user_agent: String,
    pub created_at: i64,
    pub expires_at: i64,
}

/// Who may create an account. The first account can always be created, so a new instance can be set up.
#[model]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Registration {
    /// Only people with a valid invite link.
    #[default]
    InviteOnly,
    Open,
}

impl Registration {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InviteOnly => "invite-only",
            Self::Open => "open",
        }
    }

    pub fn parse(value: &str) -> Self {
        if value == "open" { Self::Open } else { Self::InviteOnly }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TokenPurpose {
    VerifyEmail,
    ResetPassword,
}

impl TokenPurpose {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::VerifyEmail => "verify_email",
            Self::ResetPassword => "reset_password",
        }
    }
}

/// A one-time link sent by email; only its hash is stored.
#[derive(Clone, Debug)]
pub struct Token {
    pub hash: String,
    pub user_id: String,
    pub purpose: TokenPurpose,
    pub expires_at: i64,
}
