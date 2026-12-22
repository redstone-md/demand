//! The owner's limits: who sees and changes one, and its form, checked against the owner's servers.

use std::collections::BTreeMap;

use voltrs::{Error, Result};

use super::RoomService;
use crate::access::domain::{Actor, Capability};
use crate::app::now;
use crate::room::domain::Limit;
use crate::servers::Servers;

/// A limit decides beside whom servers run, which is a server setting; it needs that on every server of the
/// owner, since any of them can be added.
pub const MANAGE: Capability = Capability::ServerSettings;

const MAX_NAME: usize = 60;
/// More places than one owner has servers in practice.
pub const MAX_RUNNING: u32 = 100;
/// The form field of a server is this and its id.
pub const SERVER_FIELD: &str = "server.";

/// The form as sent.
pub struct LimitDraft {
    pub name: String,
    pub max_running: String,
    pub open_swap: bool,
    /// `server.<id>` fields, `on` for the servers under the limit.
    pub fields: BTreeMap<String, String>,
}

impl LimitDraft {
    fn servers(&self) -> Vec<String> {
        let ticked = self.fields.iter().filter(|(_, value)| value.trim() == "on");
        ticked.filter_map(|(field, _)| field.strip_prefix(SERVER_FIELD)).map(str::to_owned).collect()
    }
}

impl RoomService {
    pub async fn of_server(&self, server_id: &str) -> Result<Option<Limit>> {
        self.limits.of_server(server_id).await
    }

    pub async fn server_ids(&self, id: &str) -> Result<Vec<String>> {
        self.limits.servers(id).await
    }

    /// Every limit of `owner_id`, by name.
    pub async fn owned_by(&self, owner_id: &str) -> Result<Vec<Limit>> {
        self.limits.owned_by(&[owner_id.to_owned()]).await
    }

    /// The actor's limits and those of other owners they see at least one server of, by name.
    pub async fn list(&self, actor: &Actor) -> Result<Vec<Limit>> {
        let mut owners = vec![actor.id().to_owned()];
        owners.extend(actor.reach(Capability::ServerView).map(|grant| grant.grantor_id.clone()));
        let mut seen = Vec::new();
        for limit in self.limits.owned_by(&owners).await? {
            if self.sees(actor, &limit).await? {
                seen.push(limit);
            }
        }
        Ok(seen)
    }

    /// The limit if the actor may change it; a 404 when they may not even see it.
    pub async fn manageable(&self, actor: &Actor, id: &str) -> Result<Limit> {
        let limit = self.limits.get(id).await?.ok_or_else(Error::not_found)?;
        if !self.sees(actor, &limit).await? {
            return Err(Error::not_found());
        }
        actor.require(&limit.owner_id, MANAGE, None)?;
        Ok(limit)
    }

    /// Creates a limit of `owner_id` from the form.
    pub async fn create(&self, owner_id: &str, draft: LimitDraft) -> Result<Limit> {
        let at = now();
        let empty = Limit {
            id: uuid::Uuid::now_v7().to_string(),
            owner_id: owner_id.to_owned(),
            name: String::new(),
            max_running: 1,
            open_swap: false,
            created_at: at,
            updated_at: at,
        };
        self.update(empty, draft).await
    }

    /// Applies the form. A lower number stops nothing by itself: the next start makes the room it needs.
    pub async fn update(&self, limit: Limit, draft: LimitDraft) -> Result<Limit> {
        let (limit, servers) = self.checked(limit, draft).await?;
        self.limits.save(&limit, &servers).await?;
        Ok(limit)
    }

    pub async fn delete(&self, limit: &Limit) -> Result<()> {
        self.limits.delete(&limit.id).await
    }

    pub async fn forget_server(&self, server_id: &str) -> Result<()> {
        self.limits.forget_server(server_id).await
    }

    async fn sees(&self, actor: &Actor, limit: &Limit) -> Result<bool> {
        if actor.can(&limit.owner_id, MANAGE, None) {
            return Ok(true);
        }
        let servers = self.limits.servers(&limit.id).await?;
        Ok(servers.iter().any(|id| actor.can(&limit.owner_id, Capability::ServerView, Some(id))))
    }

    /// `limit` with the form applied, and the ids of its servers.
    async fn checked(&self, limit: Limit, draft: LimitDraft) -> Result<(Limit, Vec<String>)> {
        let mut errors: Vec<(String, String)> = Vec::new();
        let ids = draft.servers();
        let name = draft.name.trim().to_owned();
        if name.is_empty() || name.chars().count() > MAX_NAME {
            errors.push(("name".into(), format!("Use 1 to {MAX_NAME} characters")));
        }
        let max_running = draft.max_running.trim().parse().ok().filter(|places| (1..=MAX_RUNNING).contains(places));
        if max_running.is_none() {
            errors.push(("maxRunning".into(), format!("Use 1 to {MAX_RUNNING}")));
        }
        for id in &ids {
            let field = format!("{SERVER_FIELD}{id}");
            let server = self.app()?.state::<Servers>().service.find(id).await?;
            if server.is_none_or(|server| server.owner_id != limit.owner_id) {
                errors.push((field, "Choose servers of this account".into()));
            } else if self.of_server(id).await?.is_some_and(|other| other.id != limit.id) {
                errors.push((field, "This server is already under another limit".into()));
            }
        }
        if !errors.is_empty() {
            return Err(Error::validation(errors));
        }
        let max_running = max_running.unwrap_or(1);
        Ok((Limit { name, max_running, open_swap: draft.open_swap, updated_at: now(), ..limit }, ids))
    }
}
