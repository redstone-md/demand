//! Finishing the jobs of the last run: each server's on its own, once its agent says what became of it.

use std::time::Duration;

use tokio::time::{Instant, sleep};
use voltrs::{AppHandle, Error, Result, log};

use crate::access::Access;
use crate::app::now_ms;
use crate::auth::Auth;
use crate::bridges::Bridges;
use crate::jobs::Jobs;
use crate::jobs::domain::{Job, JobKind, Left, left_over};
use crate::lifecycle::Lifecycle;
use crate::machines::Machines;
use crate::machines::domain::{RunPhase, ServerRun};
use crate::room::Room;
use crate::room::application::Starter;
use crate::servers::Servers;
use crate::servers::domain::{IdlePolicy, Server};
use crate::storage::Storage;
use crate::storage::application::{BackupServer, JobRequest};

const POLL: Duration = Duration::from_secs(1);
/// How long agents get to connect again. A cloud machine that sleeps never does.
const CONNECT_LIMIT: Duration = Duration::from_secs(90);
/// The reports of a machine's servers follow its connection.
const REPORTS: Duration = Duration::from_secs(3);
/// How long a start waits for a stop and the backup after it.
const REST_LIMIT: Duration = Duration::from_secs(60 * 60);

pub async fn resume(app: AppHandle, jobs: Vec<Job>) {
    let records: Vec<(String, String)> = jobs.iter().map(|job| (job.server_id.clone(), job.id.clone())).collect();
    let mut left = left_over(jobs, now_ms());
    for (server_id, _) in &records {
        left.entry(server_id.clone()).or_default();
    }
    for (server_id, left) in left {
        let app = app.clone();
        let ids: Vec<String> = records.iter().filter(|(id, _)| *id == server_id).map(|(_, id)| id.clone()).collect();
        tokio::spawn(async move {
            if let Err(error) = (Resume { app: &app, server_id: &server_id }).run(&left).await {
                log::error(&format!("server {server_id}: a job was not finished: {}", error.message()));
            }
            // A knock that waits again is under the same id.
            let waits = app.state::<Bridges>().service.knock_waits(&server_id);
            for id in ids.into_iter().filter(|id| !waits || *id != Job::knock_id(&server_id)) {
                app.state::<Jobs>().service.end(&id).await;
            }
        });
    }
}

struct Resume<'a> {
    app: &'a AppHandle,
    server_id: &'a str,
}

impl Resume<'_> {
    async fn run(&self, left: &Left) -> Result<()> {
        if *left == Left::default() {
            return Ok(());
        }
        let Some(server) = self.server().await? else { return Ok(()) };
        self.connected(&server).await;
        if left.release.is_some() {
            // A knock beside it is still answered.
            if let Err(error) = self.release(&server).await {
                log::error(&format!("server {}: its release was not finished: {}", server.id, error.message()));
            }
        }
        if let Some(job) = &left.backup {
            self.back_up(&server, job.detail.is_some()).await?;
        }
        match &left.start {
            Some(job) if job.kind == JobKind::Knock => {
                self.app.state::<Bridges>().service.knock_again(self.server_id).await
            }
            Some(job) => self.start(job).await,
            None => Ok(()),
        }
    }

    async fn server(&self) -> Result<Option<Server>> {
        self.app.state::<Servers>().service.find(self.server_id).await
    }

    /// The outer `None` while the server's machine is not connected.
    fn seen(&self, server: &Server) -> Option<Option<ServerRun>> {
        self.app.state::<Machines>().service.live().server_run(server.machine_id.as_deref()?, &server.id)
    }

    async fn connected(&self, server: &Server) {
        let since = Instant::now();
        while server.machine_id.is_some() && self.seen(server).is_none() && since.elapsed() < CONNECT_LIMIT {
            sleep(POLL).await;
        }
        sleep(REPORTS).await;
    }

    /// Goes on with a release. A server that runs again is left to the idle check.
    async fn release(&self, server: &Server) -> Result<()> {
        let Some(machine_id) = server.machine_id.as_deref() else { return Ok(()) };
        if self.app.state::<Machines>().service.get(machine_id).await?.is_none() {
            // Cut short between the machine's end and the note of it.
            return self.app.state::<Servers>().service.unassign(&server.id, machine_id).await;
        }
        let Some(run) = self.seen(server) else {
            return Err(Error::bad_request("its machine did not connect, so it was not released"));
        };
        let ondemand = &self.app.state::<Lifecycle>().ondemand;
        let down = run.is_none_or(|run| !run.is_up() || run.phase == RunPhase::Stopping);
        if down && ondemand.policy(server).await? == IdlePolicy::Release {
            log::info(&format!("server {}: its release goes on", server.id));
            ondemand.release(server).await?;
        }
        Ok(())
    }

    /// Takes the backup again: whether the agent finished the last one is not known here.
    async fn back_up(&self, server: &Server, after_crash: bool) -> Result<()> {
        let Some(storage) = &self.app.state::<Storage>().service else { return Ok(()) };
        let (Some(machine_id), Some(run)) = (server.machine_id.as_deref(), self.seen(server)) else { return Ok(()) };
        if run.is_some_and(|run| run.is_up()) || storage.busy(&server.id) {
            return Ok(());
        }
        let hold = self.app.state::<Machines>().service.hold(machine_id);
        log::info(&format!("server {}: its backup is taken again", server.id));
        storage.enqueue(&BackupServer::of(server), JobRequest::Snapshot { after_crash }, hold).await.map(drop)
    }

    async fn start(&self, job: &Job) -> Result<()> {
        let since = Instant::now();
        let server = loop {
            let Some(server) = self.server().await? else { return Ok(()) };
            let phase = self.seen(&server).flatten().map(|run| run.phase);
            match phase {
                None | Some(RunPhase::Offline | RunPhase::Failed) if !self.busy(&server) => break server,
                None | Some(RunPhase::Offline | RunPhase::Failed | RunPhase::Stopping) => {}
                Some(_) => return Ok(()),
            }
            if since.elapsed() > REST_LIMIT {
                return Err(Error::bad_request("its world was not at rest in time, so it was not started"));
            }
            sleep(POLL).await;
        };
        let Some(by) = self.starter(job).await? else { return Ok(()) };
        let room = &self.app.state::<Room>().service;
        // Nothing stops for a restart after a crash.
        if job.detail.is_some() && !room.has_room(&server, by.clone()).await? {
            return Ok(());
        }
        log::info(&format!("server {}: its start, cut short by a restart of Demand, goes on", server.id));
        room.start(&server, by).await.map(drop)
    }

    fn busy(&self, server: &Server) -> bool {
        self.app.state::<Storage>().service.as_ref().is_some_and(|storage| storage.busy(&server.id))
            || self.app.state::<Lifecycle>().ondemand.not_releasing(&server.id).is_err()
    }

    /// Whoever asked, with the access they have now; `None` when their account is gone.
    async fn starter(&self, job: &Job) -> Result<Option<Starter>> {
        let actor = match &job.actor_id {
            Some(id) => {
                let Some(user) = self.app.state::<Auth>().accounts.find(id).await? else { return Ok(None) };
                Some(self.app.state::<Access>().service.actor(user).await?)
            }
            None => None,
        };
        let (name, restart) = (job.name.clone(), job.detail.clone());
        Ok(Some(Starter { name, actor, create_machine: job.create_machine, restart }))
    }
}
