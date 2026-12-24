//! Enrolment: one-time tokens, and the machine a spent token becomes.

use demand_protocol::JoinToken;
use voltrs::{Error, Result};

use super::{IssuedToken, MAX_NAME, MachineService, TOKEN_TTL_SECONDS};
use crate::access::domain::{Actor, Capability};
use crate::app::now;
use crate::auth::application::secrets::digest;
use crate::machines::domain::{EnrolmentToken, Machine, MachineFacts};

/// The script that installs the agent from a release on GitHub, enrols the machine and starts the service.
pub const AGENT_INSTALL_URL: &str = "https://raw.githubusercontent.com/redstone-md/demand/main/deploy/install/agent.sh";

impl IssuedToken {
    /// One line that installs the agent with the install script, joins and starts it as a service. `download_url`
    /// is where this panel's own agent is.
    pub fn install_command(&self, download_url: &str) -> String {
        let version = release(download_url).map(|tag| format!("--version {tag} ")).unwrap_or_default();
        format!("curl -fsSL {AGENT_INSTALL_URL} | sudo sh -s -- {version}--join {}", self.join)
    }
}

/// The release a panel's agent comes from. Without naming it the script takes the latest one, which may not fit the
/// panel, and there is none while all are pre-releases.
fn release(download_url: &str) -> Option<&str> {
    let tag = download_url.split_once("/releases/download/")?.1.split('/').next()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    (tag.starts_with('v') && tag.chars().all(plain)).then_some(tag)
}

impl MachineService {
    /// A one-time token that enrols a machine named `name` for `owner_id`, with the command that uses it.
    pub async fn issue(&self, owner_id: &str, name: &str) -> Result<IssuedToken> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            return Err(Error::validation([("name", format!("Use 1 to {MAX_NAME} characters."))]));
        }
        let secret = uuid::Uuid::new_v4().simple().to_string();
        let created_at = now();
        let token = EnrolmentToken {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner_id.to_owned(),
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

    /// Unspent tokens of the actor and of owners who let them manage machines.
    pub async fn pending(&self, actor: &Actor) -> Result<Vec<EnrolmentToken>> {
        let mut tokens = self.tokens.pending(actor.id(), now()).await?;
        for grant in actor.reach(Capability::MachinesManage) {
            tokens.extend(self.tokens.pending(&grant.grantor_id, now()).await?);
        }
        Ok(tokens)
    }

    /// Gives the machines and unspent tokens of owner `from` to owner `to`.
    pub async fn hand_over(&self, from: &str, to: &str) -> Result<()> {
        self.tokens.hand_over(from, to).await?;
        self.machines.hand_over(from, to).await
    }

    /// Deletes an unspent token, and what was made to use it, such as a cloud instance still booting.
    pub async fn revoke_token(&self, actor: &Actor, id: &str) -> Result<()> {
        let token = self.tokens.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&token.owner_id, Capability::MachinesManage, None)?;
        self.drop_token(id).await
    }

    /// Deletes a token already checked by the caller.
    pub async fn drop_token(&self, id: &str) -> Result<()> {
        if self.tokens.get(id).await?.is_none() {
            return Err(Error::not_found());
        }
        if let Some(waker) = self.waker.get() {
            waker.removed(id).await?;
        }
        self.tokens.delete(id).await
    }

    /// Spends the token with this secret and certifies the key in `csr_pem` as a new machine, whose id is
    /// the token's: whoever issued the token, such as a cloud machine, knows the machine before it exists.
    pub async fn enrol(&self, secret: &str, csr_pem: &str) -> Result<(Machine, String)> {
        let token = self
            .tokens
            .take(&digest(&secret.to_ascii_lowercase()), now())
            .await?
            .ok_or_else(|| Error::unauthorized("the token is unknown, used or expired"))?;
        // Demand creates and deletes cloud machines itself, so only own ones are offered to automatic placement.
        let auto_placement = !self.is_cloud(&token.id).await?;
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
                    auto_placement,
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

#[cfg(test)]
mod tests {
    use super::{AGENT_INSTALL_URL, release};

    #[test]
    fn the_install_url_names_the_script_in_this_repository() {
        let path = AGENT_INSTALL_URL.split("/main/").nth(1).expect("a path on main");
        let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path);
        assert!(script.is_file(), "{} is missing", script.display());
    }

    #[test]
    fn a_pre_release_panel_asks_for_its_own_agent() {
        let of =
            |path: &str| format!("https://github.com/redstone-md/demand/releases/{path}/demand-agent-linux-{{arch}}");
        assert_eq!(release(&of("download/v0.1.0-rc.5")), Some("v0.1.0-rc.5"));
        assert_eq!(release(&of("latest/download")), None);
        assert_eq!(release(&of("download/v1;reboot")), None);
    }
}
