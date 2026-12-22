//! Use cases of the setup: the link that opens it, the first account, the wizard's progress, and what people have
//! been shown.

#[cfg(test)]
mod tests;

use std::sync::{Arc, OnceLock};

use tokio::sync::Mutex;
use voltrs::{Error, Result};

use crate::app::now;
use crate::auth::application::AccountService;
use crate::auth::domain::{Founder, User};
use crate::machines::application::MachineService;
use crate::setup::domain::{Mark, MarkRepository, NOBODY, SetupCode, SetupRecord, SetupRepository, SetupStep};

/// Why the first account was refused.
pub const WRONG_CODE: &str = "This setup code does not match. Copy the link from the installer or the log again.";

pub struct SetupService {
    setup: Arc<dyn SetupRepository>,
    marks: Arc<dyn MarkRepository>,
    accounts: Arc<AccountService>,
    app_url: String,
    machines: OnceLock<Arc<MachineService>>,
    /// One first account at a time: two people with the same link must not both become the admin.
    founding: Mutex<()>,
}

impl SetupService {
    pub fn new(
        setup: Arc<dyn SetupRepository>,
        marks: Arc<dyn MarkRepository>,
        accounts: Arc<AccountService>,
        app_url: String,
    ) -> Self {
        Self { setup, marks, accounts, app_url, machines: OnceLock::new(), founding: Mutex::new(()) }
    }

    /// Set once at start; the machines module is registered on its own.
    pub fn set_machines(&self, machines: Arc<MachineService>) {
        let _ = self.machines.set(machines);
    }

    /// Whether the instance still waits for its first account.
    pub async fn waits(&self) -> Result<bool> {
        Ok(self.accounts.count().await? == 0)
    }

    /// The address that opens the setup, with its code; `None` once there is an account.
    pub async fn link(&self) -> Result<Option<String>> {
        Ok(self.code().await?.map(|code| format!("{}/setup?code={code}", self.app_url)))
    }

    /// The code of an instance without accounts, made when it has none yet.
    async fn code(&self) -> Result<Option<SetupCode>> {
        if !self.waits().await? {
            return Ok(None);
        }
        let record = self.setup.load().await?.unwrap_or_default();
        if let Some(code) = record.code {
            return Ok(Some(code));
        }
        // A fresh record: whatever an earlier owner of this database did no longer counts.
        let code = SetupCode::random();
        self.setup.save(&SetupRecord { code: Some(code.clone()), ..SetupRecord::default() }).await?;
        Ok(Some(code))
    }

    /// Whether `text` is the code the first account needs.
    pub async fn accepts(&self, text: &str) -> Result<bool> {
        let Some(given) = SetupCode::parse(text) else { return Ok(false) };
        Ok(self.code().await?.is_some_and(|code| code.matches(&given)))
    }

    /// Lets `create` make the first account if `code` is right; that account gets what was set up before it.
    pub async fn found<F>(&self, code: &str, create: impl FnOnce(Founder) -> F) -> Result<User>
    where
        F: Future<Output = Result<User>>,
    {
        let _turn = self.founding.lock().await;
        if !self.accepts(code).await? {
            return Err(Error::forbidden(WRONG_CODE));
        }
        let user = create(Founder::proven()).await?;
        self.setup.save(&SetupRecord { founder_id: Some(user.id.clone()), ..SetupRecord::default() }).await?;
        self.hand_over(&user.id).await?;
        Ok(user)
    }

    /// The wizard's step for `user_id`; `None` for anyone but the founder, and after the wizard.
    pub async fn progress(&self, user_id: &str) -> Result<Option<SetupStep>> {
        let record = self.setup.load().await?.unwrap_or_default();
        if !record.in_progress_for(user_id) {
            return Ok(None);
        }
        // A machine the installer was joining while the account was made arrives after the first hand-over.
        self.hand_over(user_id).await?;
        Ok(Some(record.step))
    }

    pub async fn go_to(&self, user_id: &str, step: SetupStep) -> Result<()> {
        match self.setup.load().await? {
            Some(record) if record.in_progress_for(user_id) => self.setup.save(&SetupRecord { step, ..record }).await,
            _ => Ok(()),
        }
    }

    /// Ends the wizard, at its last page or before.
    pub async fn finish(&self, user_id: &str) -> Result<()> {
        match self.setup.load().await? {
            Some(record) if record.in_progress_for(user_id) => {
                self.setup.save(&SetupRecord { finished_at: Some(now()), ..record }).await
            }
            _ => Ok(()),
        }
    }

    /// Whether `user_id` set this instance up with the wizard and has not closed the list of first things to do.
    pub async fn shows_checklist(&self, user_id: &str) -> Result<bool> {
        let founder = self.setup.load().await?.and_then(|record| record.founder_id);
        Ok(founder.as_deref() == Some(user_id) && !self.marks.has(user_id, Mark::Checklist).await?)
    }

    pub async fn has_seen(&self, user_id: &str, mark: Mark) -> Result<bool> {
        self.marks.has(user_id, mark).await
    }

    pub async fn mark_seen(&self, user_id: &str, mark: Mark) -> Result<()> {
        self.marks.set(user_id, mark).await
    }

    /// The account machines set up now belong to: the founder, the first account, or nobody yet.
    pub async fn machine_owner(&self) -> Result<String> {
        Ok(self.accounts.first().await?.map_or_else(|| NOBODY.to_owned(), |user| user.id))
    }

    async fn hand_over(&self, user_id: &str) -> Result<()> {
        match self.machines.get() {
            Some(machines) => machines.hand_over(NOBODY, user_id).await,
            None => Ok(()),
        }
    }
}
