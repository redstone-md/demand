//! Connecting a cloud drive: the owner consents on the provider's page, and the callback's code becomes a
//! target whose sealed secret is the refresh token. The browser and the agent never see that token.

use voltrs::prelude::*;

use super::{StorageService, invalid};
use crate::app::now;
use crate::auth::domain::User;
use crate::storage::config::env_prefix;
use crate::storage::domain::{StorageKind, StorageTarget, TargetSettings};
use crate::storage::oauth::{Authorization, Return};

const MAX_NAME: usize = 60;

/// A drive as the Storage page offers it.
#[model]
pub struct DriveOption {
    pub kind: StorageKind,
    pub name: String,
    /// False until the operator sets the drive's OAuth app.
    pub enabled: bool,
    /// The variables that enable it: `<prefix>_CLIENT_ID` and `<prefix>_CLIENT_SECRET`.
    pub env_prefix: String,
    /// The redirect URI to register with the provider.
    pub redirect_uri: String,
    /// Where the Connect button goes.
    pub connect_path: String,
    /// The provider redirects to a loopback address that does not load, and the owner pastes it back: the
    /// drive uses a client built into Demand.
    pub paste: bool,
}

impl StorageService {
    pub fn drive_options(&self) -> Vec<DriveOption> {
        StorageKind::DRIVES
            .into_iter()
            .map(|kind| DriveOption {
                kind,
                name: kind.title().to_owned(),
                enabled: self.drives.enabled(kind),
                env_prefix: env_prefix(kind).to_owned(),
                redirect_uri: self.drives.redirect_uri(kind),
                connect_path: format!("/storage/oauth/{}", kind.as_str()),
                paste: self.drives.returns(kind) == Some(Return::Paste),
            })
            .collect()
    }

    /// The drive named in a route, if this instance has its app.
    pub fn drive_kind(&self, id: &str) -> Option<StorageKind> {
        StorageKind::parse(id).filter(|kind| kind.is_drive() && self.drives.enabled(*kind))
    }

    pub fn authorize_drive(&self, kind: StorageKind) -> Result<Authorization> {
        self.drives.authorize(kind)
    }

    /// Finishes the flow: trades the code for tokens and stores the drive with its refresh token sealed.
    pub async fn connect_drive(
        &self,
        owner: &User,
        kind: StorageKind,
        name: &str,
        code: String,
        verifier: String,
    ) -> Result<StorageTarget> {
        let name = match name.trim() {
            "" => kind.title().to_owned(),
            name if name.chars().count() > MAX_NAME => {
                return Err(invalid("name", &format!("Use 1 to {MAX_NAME} characters.")));
            }
            name => name.to_owned(),
        };
        let tokens = self.drives.exchange(kind, code, verifier).await?;
        let refresh_token = tokens.refresh_token.unwrap_or_default();
        let target = StorageTarget {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            name,
            kind,
            settings: TargetSettings { prefix: kind.drive_folder().to_owned(), ..TargetSettings::default() },
            sealed_secret: Some(self.sealer.seal(&refresh_token)?),
            created_at: now(),
        };
        self.targets.insert(&target).await?;
        Ok(target)
    }
}
