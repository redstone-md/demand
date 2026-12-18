//! The contract every DNS service implements. Cloudflare is the first; Hetzner DNS, deSEC and Route 53
//! are planned, each a new `DnsProvider` and a `DnsProviderKind`.

use std::fmt;

use async_trait::async_trait;

use super::{DesiredRecord, DnsProviderKind, ExistingRecord};

/// A zone a token can edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ZoneInfo {
    pub id: String,
    pub name: String,
}

/// Why a provider call failed, in words the owner can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DnsError {
    /// The token is wrong, expired, or lacks the permission.
    Denied(String),
    NotFound,
    /// The provider refused the request, with its message.
    Rejected(String),
    /// The provider could not be reached or answered with something unreadable.
    Unavailable(String),
}

impl fmt::Display for DnsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Denied(message) => write!(f, "The DNS provider refused the token: {message}"),
            Self::NotFound => f.write_str("The DNS provider does not know this zone or record."),
            Self::Rejected(message) => write!(f, "The DNS provider refused the change: {message}"),
            Self::Unavailable(message) => write!(f, "The DNS provider cannot be reached: {message}"),
        }
    }
}

/// One account at a DNS service, opened with its token.
#[async_trait]
pub trait DnsProvider: Send + Sync {
    /// The zones the token can edit.
    async fn zones(&self) -> Result<Vec<ZoneInfo>, DnsError>;
    /// The records at exactly `name`, of every kind.
    async fn records(&self, zone_id: &str, name: &str) -> Result<Vec<ExistingRecord>, DnsError>;
    /// One record by id; `None` when it is gone.
    async fn record(&self, zone_id: &str, id: &str) -> Result<Option<ExistingRecord>, DnsError>;
    /// Creates the record with `comment` and returns its id.
    async fn create(&self, zone_id: &str, record: &DesiredRecord, comment: &str) -> Result<String, DnsError>;
    async fn update(&self, zone_id: &str, id: &str, record: &DesiredRecord, comment: &str) -> Result<(), DnsError>;
    async fn delete(&self, zone_id: &str, id: &str) -> Result<(), DnsError>;
}

/// Opens a provider of a kind with a token; tests hand in fakes.
pub trait ProviderFactory: Send + Sync {
    fn open(&self, kind: DnsProviderKind, token: &str) -> Box<dyn DnsProvider>;
}
