//! Servers, machines and clouds, read from their modules.

use async_trait::async_trait;
use voltrs::{AppHandle, Result};

use crate::clouds::Clouds;
use crate::machines::Machines;
use crate::machines::domain::RunPhase;
use crate::notifications::application::{Credits, Subject, World};
use crate::servers::Servers;

pub struct AppWorld {
    app: AppHandle,
}

impl AppWorld {
    pub fn new(app: AppHandle) -> Self {
        Self { app }
    }
}

#[async_trait]
impl World for AppWorld {
    async fn server(&self, id: &str) -> Result<Option<Subject>> {
        let server = self.app.state::<Servers>().service.find(id).await?;
        Ok(server.map(|server| Subject { owner_id: server.owner_id, name: server.name }))
    }

    async fn machine(&self, id: &str) -> Result<Option<Subject>> {
        let machine = self.app.state::<Machines>().service.get(id).await?;
        Ok(machine.map(|machine| Subject { owner_id: machine.owner_id, name: machine.name }))
    }

    async fn is_cloud(&self, machine_id: &str) -> Result<bool> {
        self.app.state::<Machines>().service.is_cloud(machine_id).await
    }

    fn phase(&self, machine_id: &str, server_id: &str) -> Option<RunPhase> {
        Some(self.app.state::<Machines>().service.live().server_run(machine_id, server_id)??.phase)
    }

    async fn credits(&self, owner_id: &str) -> Result<Vec<Credits>> {
        let Some(clouds) = &self.app.state::<Clouds>().service else { return Ok(Vec::new()) };
        let spending = clouds.spending(owner_id).await?;
        let entered = spending.accounts.into_iter().filter_map(|account| {
            Some(Credits {
                account_id: account.account_id,
                name: account.name,
                credits: account.credits?,
                left: account.left?,
                set_at: account.set_at?,
                expires_at: account.expires_at,
            })
        });
        Ok(entered.collect())
    }
}
