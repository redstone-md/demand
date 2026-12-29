//! Releasing an idle server: stop it, back it up and verify the backup, and only then give the machine back,
//! deleting a cloud machine with its disk when no other server uses it. A failed backup deletes nothing: the
//! machine sleeps instead.

use async_trait::async_trait;
use voltrs::{Error, Result};

use super::journal::Journal;
use crate::lifecycle::domain::{Cycle, Stage};
use crate::servers::domain::Server;

/// What a release does to the world; the live implementation talks to machines, storage and clouds.
#[async_trait]
pub trait ReleaseSteps: Send + Sync {
    /// Keeps the machine awake from the stop until the backup ends.
    type Guard: Send;
    fn hold(&self, machine_id: &str) -> Self::Guard;
    /// Stops the server and waits until its machine reports it stopped.
    async fn stop(&self, server: &Server, machine_id: &str) -> Result<()>;
    /// Takes a snapshot and waits for it to be written and verified.
    async fn backup(&self, server: &Server, machine_id: &str, guard: Self::Guard) -> Result<()>;
    /// Whether the machine may go with the release: a cloud machine Demand made for this server alone.
    async fn may_delete(&self, server: &Server, machine_id: &str) -> Result<bool>;
    /// Whether the server is still stopped and its backup holds all its files, checked right before its machine or
    /// files go.
    async fn untouched(&self, server: &Server, machine_id: &str) -> Result<bool>;
    async fn delete_machine(&self, server: &Server, machine_id: &str) -> Result<()>;
    /// Removes the server's files from an own machine; the machine stays.
    async fn free_slot(&self, server: &Server, machine_id: &str) -> Result<()>;
    /// Forgets the machine on the server, so the next start places it again.
    async fn unassign(&self, server: &Server, machine_id: &str) -> Result<()>;
    /// Writes a step into the server's console while its machine is connected.
    fn note(&self, server: &Server, machine_id: &str, stage: Stage, detail: &str);
}

/// Runs one release of `server`, recording each stage in `journal`.
pub async fn release<S: ReleaseSteps>(steps: &S, journal: &Journal, server: &Server) -> Result<()> {
    let machine_id = server.machine_id.clone().ok_or_else(|| Error::bad_request("The server has no machine."))?;
    journal.begin(&server.id, Cycle::Release);
    let enter = |stage: Stage| {
        journal.enter(&server.id, stage);
        steps.note(server, &machine_id, stage, "");
    };
    let outcome = async {
        let guard = steps.hold(&machine_id);
        enter(Stage::Stopping);
        steps.stop(server, &machine_id).await?;
        enter(Stage::BackingUp);
        if let Err(error) = steps.backup(server, &machine_id, guard).await {
            return Err(Error::bad_request(format!(
                "The backup failed, so the machine was kept and sleeps instead: {}",
                error.message()
            )));
        }
        // What was played or changed after the backup would go with the machine.
        if !steps.untouched(server, &machine_id).await? {
            return Err(Error::conflict(
                "The server was started or its files changed during the release, so its machine was kept.",
            ));
        }
        if steps.may_delete(server, &machine_id).await? {
            enter(Stage::DeletingMachine);
            steps.delete_machine(server, &machine_id).await?;
        } else {
            enter(Stage::FreeingSlot);
            steps.free_slot(server, &machine_id).await?;
        }
        steps.unassign(server, &machine_id).await?;
        enter(Stage::Released);
        Ok(())
    }
    .await;
    if let Err(error) = &outcome {
        steps.note(server, &machine_id, Stage::BackingUp, error.message());
    }
    journal.finish(&server.id, outcome.as_ref().err().map(|error| error.message().to_owned()));
    outcome
}
