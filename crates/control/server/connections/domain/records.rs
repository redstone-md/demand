use async_trait::async_trait;
use voltrs::Result;
use voltrs::prelude::*;

/// What a connected app may do.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    /// Reads what the panel shows and changes nothing.
    View,
    /// Everything its account can do, but for the account itself.
    Manage,
}

impl Scope {
    pub const ALL: [Scope; 2] = [Scope::View, Scope::Manage];

    pub fn as_str(self) -> &'static str {
        match self {
            Scope::View => "view",
            Scope::Manage => "manage",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.as_str() == text)
    }

    /// The scopes of a token as OAuth writes them: full control includes viewing.
    pub fn granted(self) -> &'static str {
        match self {
            Scope::View => "view",
            Scope::Manage => "view manage",
        }
    }
}

/// An app that registered itself. Anyone may register, so its name proves nothing.
#[derive(Clone, Debug)]
pub struct Client {
    pub id: String,
    pub name: String,
    pub redirect_uris: Vec<String>,
    pub created_at: i64,
}

/// A person's approval of an app: first a one-time code, then a pair of tokens. Only SHA-256 hashes are kept.
#[derive(Clone, Debug)]
pub struct Grant {
    pub id: String,
    pub user_id: String,
    pub client_id: String,
    pub client_name: String,
    pub scope: Scope,
    pub redirect_uri: String,
    pub code_hash: String,
    pub code_challenge: String,
    pub code_expires_at: i64,
    pub tokens: Option<IssuedTokens>,
    pub created_at: i64,
    pub last_used_at: Option<i64>,
}

/// The hashes of the tokens a grant holds now.
#[derive(Clone, Debug)]
pub struct IssuedTokens {
    pub access_hash: String,
    pub access_expires_at: i64,
    pub refresh_hash: String,
    pub refresh_expires_at: i64,
    /// The part all refresh tokens of the grant share, so any of them leads back to it, however old.
    pub family_hash: String,
    /// The refresh token these replaced.
    pub replaced_hash: Option<String>,
    pub issued_at: i64,
}

/// A connected app as its owner sees it.
#[model]
#[derive(Clone, Debug)]
pub struct ConnectedApp {
    pub id: String,
    pub name: String,
    /// The site the app takes its access to.
    pub host: String,
    pub scope: Scope,
    /// Unix seconds.
    pub created_at: i64,
    /// Unix seconds; updated at most once a minute.
    pub last_used_at: Option<i64>,
}

#[async_trait]
pub trait ConnectionRepository: Send + Sync {
    async fn add_client(&self, client: &Client) -> Result<()>;
    async fn client(&self, id: &str) -> Result<Option<Client>>;
    async fn add_grant(&self, grant: &Grant) -> Result<()>;
    async fn by_code(&self, hash: &str) -> Result<Option<Grant>>;
    async fn by_access(&self, hash: &str) -> Result<Option<Grant>>;
    /// The grant whose refresh tokens share the part with this hash.
    async fn by_family(&self, hash: &str) -> Result<Option<Grant>>;
    /// Stores new tokens if the grant still holds the refresh token `current` (none before the first exchange),
    /// and says whether it did: of two requests at once, one wins.
    async fn set_tokens(&self, id: &str, current: Option<&str>, tokens: &IssuedTokens) -> Result<bool>;
    /// Grants that hold tokens, newest first.
    async fn for_user(&self, user_id: &str) -> Result<Vec<Grant>>;
    async fn touch(&self, id: &str, at: i64) -> Result<()>;
    /// Removes the grant if it belongs to `user_id`.
    async fn delete(&self, user_id: &str, id: &str) -> Result<()>;
    /// Removes the user's other grants to the same app.
    async fn delete_older(&self, grant: &Grant) -> Result<()>;
    async fn delete_for_user(&self, user_id: &str) -> Result<()>;
    /// Removes grants past their time, and apps registered before `clients_before` that hold none.
    async fn tidy(&self, now: i64, clients_before: i64) -> Result<()>;
}
