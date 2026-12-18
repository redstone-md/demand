//! Enrolment: one-time tokens, and the machine a spent token becomes.

use demand_protocol::JoinToken;
use voltrs::{Error, Result};

use super::{IssuedToken, MAX_NAME, MachineService, TOKEN_TTL_SECONDS, owns};
use crate::app::now;
use crate::auth::application::secrets::digest;
use crate::auth::domain::User;
use crate::machines::domain::{EnrolmentToken, Machine, MachineFacts};

impl MachineService {
    /// A one-time token that enrols a machine named `name` for `owner`, with the command that uses it.
    pub async fn issue(&self, owner: &User, name: &str) -> Result<IssuedToken> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(Error::validation([("name", format!("Use 1 to {MAX_NAME} characters."))]));
        }
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let created_at = now();
        let token = EnrolmentToken {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner.id.clone(),
            name: name.to_owned(),
            secret_sha256: digest(&secret),
            created_at,
            expires_at: created_at + TOKEN_TTL_SECONDS,
        };
        self.tokens.insert(&token).await?;
        let token_text = JoinToken { secret, authority_sha256: self.authority().await?.sha256().to_owned() };
        let join = format!("{} {token_text}", self.gateway_url);
        Ok(IssuedToken { token, command: format!("demand-agent join {join}"), join })
    }

    pub async fn pending(&self, owner: &User) -> Result<Vec<EnrolmentToken>> {
        self.tokens.pending(&owner.id, now()).await
    }

    /// Deletes an unspent token, and what was made to use it, such as a cloud instance still booting.
    pub async fn revoke_token(&self, viewer: &User, id: &str) -> Result<()> {
        match self.tokens.get(id).await? {
            Some(token) if owns(viewer, &token.owner_id) => {
                if let Some(waker) = self.waker.get() {
                    waker.removed(id).await?;
                }
                self.tokens.delete(id).await
            }
            _ => Err(Error::not_found()),
        }
    }

    /// Spends the token with this secret and certifies the key in `csr_pem` as a new machine, whose id is
    /// the token's: whoever issued the token, such as a cloud machine, knows the machine before it exists.
    pub async fn enrol(&self, secret: &str, csr_pem: &str) -> Result<(Machine, String)> {
        let token = self
            .tokens
            .take(&digest(&secret.to_ascii_lowercase()), now())
            .await?
            .ok_or_else(|| Error::unauthorized("the token is unknown, used or expired"))?;
        let stored = match self.authority().await.and_then(|authority| authority.sign_machine(csr_pem, &token.id)) {
            Ok((certificate_pem, certificate_sha256)) => {
                let machine = Machine {
                    id: token.id.clone(),
                    owner_id: token.owner_id.clone(),
                    name: token.name.clone(),
                    certificate_sha256,
                    facts: MachineFacts::default(),
                    enrolled_at: now(),
                    last_seen_at: None,
                    auto_placement: false,
                };
                self.machines.insert(&machine).await.map(|()| (machine, certificate_pem))
            }
            Err(error) => Err(error),
        };
        if stored.is_err() {
            // The token was spent for a machine that was never stored: give it back so the command still works.
            let _ = self.tokens.insert(&token).await;
        }
        stored
    }
}
