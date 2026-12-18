//! Invites: a single-use link that registers or signs in the invitee and attaches the grant.

use voltrs::{Error, Result};

use super::AccessService;
use crate::access::domain::{ALREADY_MEMBER, Actor, Capability, Grant, Invite, Rights, may_grant};
use crate::app::now;
use crate::auth::application::secrets::{digest, random_token};
use crate::auth::application::validation::{Validator, normalize_email};
use crate::auth::domain::User;
use crate::mail::Email;

/// How long an invite link works, in seconds.
pub const INVITE_TTL: i64 = 7 * 24 * 60 * 60;

const INVALID: &str = "This invite link is invalid, used, revoked or expired. Ask for a new one.";

/// A new or renewed invite with its link, which is not stored and is shown only now.
#[derive(Debug)]
pub struct IssuedInvite {
    pub invite: Invite,
    pub link: String,
    /// Whether the link went out by email; without SMTP it is only printed to the log.
    pub emailed: bool,
}

impl AccessService {
    /// Invites `email` into the team of `owner_id` with `rights`.
    pub async fn invite(&self, actor: &Actor, owner: &User, email: &str, rights: Rights) -> Result<IssuedInvite> {
        actor.require(&owner.id, Capability::MembersManage, None)?;
        may_grant(actor, &owner.id, &rights)?;
        let email = normalize_email(email);
        Validator::default().email(&email).check()?;
        if email == owner.email {
            return Err(Error::validation([("email", "This is the owner's own address.")]));
        }
        if email == actor.user.email {
            return Err(Error::validation([(
                "email",
                "This is your own address. Ask an owner to change your access.",
            )]));
        }
        // An invite would replace nothing: a member's access changes only through editing it.
        if let Some(existing) = self.accounts.by_email(&email).await?
            && self.grants.for_grantee(&existing.id).await?.iter().any(|grant| grant.grantor_id == owner.id)
        {
            return Err(Error::validation([("email", "This person is already a member. Edit their access instead.")]));
        }
        let token = random_token();
        let at = now();
        let invite = Invite {
            id: uuid::Uuid::now_v7().to_string(),
            grantor_id: owner.id.clone(),
            invited_by: actor.id().to_owned(),
            email,
            token_hash: digest(&token),
            rights,
            created_at: at,
            expires_at: at + INVITE_TTL,
        };
        self.invites.insert(&invite).await?;
        let link = self.link(&token);
        let emailed = self.send(&invite, owner, &link).await;
        Ok(IssuedInvite { invite, link, emailed })
    }

    /// The pending invites of a team, newest first.
    pub async fn pending(&self, owner_id: &str) -> Result<Vec<Invite>> {
        self.invites.for_grantor(owner_id).await
    }

    /// A fresh link for a pending invite, for copying again: only token hashes are kept, so the old link
    /// cannot be shown and stops working.
    pub async fn renew(&self, actor: &Actor, id: &str) -> Result<IssuedInvite> {
        let mut invite = self.managed_invite(actor, id).await?;
        let token = random_token();
        invite.token_hash = digest(&token);
        invite.expires_at = now() + INVITE_TTL;
        self.invites.rotate(&invite.id, &invite.token_hash, invite.expires_at).await?;
        Ok(IssuedInvite { invite, link: self.link(&token), emailed: false })
    }

    pub async fn revoke(&self, actor: &Actor, id: &str) -> Result<()> {
        let invite = self.managed_invite(actor, id).await?;
        self.invites.delete(&invite.id).await
    }

    /// The invite behind a link, if it can still be used, with its owner.
    pub async fn preview(&self, token: &str) -> Result<Option<(Invite, User)>> {
        let Some(invite) = self.invites.by_token(&digest(token)).await? else { return Ok(None) };
        if invite.expires_at <= now() {
            return Ok(None);
        }
        Ok(self.accounts.find(&invite.grantor_id).await?.map(|owner| (invite, owner)))
    }

    /// Uses the link: `user` gets the invite's rights in the owner's team. The link is spent even if the
    /// grant cannot be stored, so a retry needs a new invite rather than racing a second use.
    pub async fn accept(&self, token: &str, user: &User) -> Result<Grant> {
        let (invite, _) = self.preview(token).await?.ok_or_else(|| Error::bad_request(INVALID))?;
        if invite.grantor_id == user.id {
            return Err(Error::bad_request("This invite is for your own Demand. Send it to the person you invited."));
        }
        // The link may have been forwarded or leaked: only the invited, verified address can use it.
        if !invite.is_for(&user.email) || !user.email_verified {
            let to = invite.masked_email();
            return Err(Error::forbidden(format!("This invite is for {to}; sign in with that account.")));
        }
        if self.grants.for_grantee(&user.id).await?.iter().any(|grant| grant.grantor_id == invite.grantor_id) {
            return Err(Error::conflict(ALREADY_MEMBER));
        }
        let invite = self.invites.take(&invite.token_hash).await?.ok_or_else(|| Error::bad_request(INVALID))?;
        let at = now();
        let grant = Grant {
            id: uuid::Uuid::now_v7().to_string(),
            grantor_id: invite.grantor_id,
            grantee_id: user.id.clone(),
            invited_by: invite.invited_by,
            rights: invite.rights,
            created_at: at,
            updated_at: at,
            last_seen_at: None,
        };
        self.grants.insert(&grant).await?;
        Ok(grant)
    }

    /// Creates the invitee's account with the invite's address, verified since the link reached it, and
    /// attaches the grant.
    pub async fn register(&self, token: &str, name: &str, password: String) -> Result<User> {
        let (invite, _) = self.preview(token).await?.ok_or_else(|| Error::bad_request(INVALID))?;
        let user = self.accounts.register_invited(name, &invite.email, password).await?;
        // A link spent or revoked meanwhile must not leave an account behind that no invite allowed.
        if let Err(error) = self.accept(token, &user).await {
            self.accounts.delete(&user.id).await?;
            return Err(error);
        }
        Ok(user)
    }

    async fn managed_invite(&self, actor: &Actor, id: &str) -> Result<Invite> {
        let invite = self.invites.get(id).await?.ok_or_else(Error::not_found)?;
        actor.require(&invite.grantor_id, Capability::MembersManage, None)?;
        may_grant(actor, &invite.grantor_id, &invite.rights)?;
        Ok(invite)
    }

    fn link(&self, token: &str) -> String {
        format!("{}/invite?token={token}", self.app_url)
    }

    /// Emails the link when SMTP is set up. A failed send is logged and the link is still shown to copy.
    async fn send(&self, invite: &Invite, owner: &User, link: &str) -> bool {
        let email = Email {
            to: invite.email.clone(),
            subject: format!("{} invited you to their Demand", owner.name),
            body: format!(
                "{} invited you to play on their game servers.\n\nCreate your account or sign in:\n{link}\n\nThe link \
                 works once, for 7 days.",
                owner.name
            ),
        };
        match self.mailer.send(email).await {
            Ok(()) => self.mailer.kind() == "smtp",
            Err(_) => false,
        }
    }
}
