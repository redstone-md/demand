//! Copies of servers between machines: each step control asks for runs in its own task, and a step that needs
//! the data at rest holds the server like a backup does.

use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use demand_agent::transfer::{Copy, Link, Source, Summary, receive, send};
use demand_protocol::v1::gateway_client::GatewayClient;
use demand_protocol::v1::transfer_frame::Body;
use demand_protocol::v1::{
    AdoptCopy, CopyCommand, CopyDone, CopyProgress, CopyUpdate, HomePlace, LiveCopy, RetireServer, SendCopy,
    ServerHome, ServerHomes, ServerPhase, TransferFrame, agent_message, copy_command, copy_update,
};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tonic::transport::Channel;

use super::{Supervisor, lock};
use crate::session::log;

type Client = GatewayClient<Channel>;

/// Frames waiting on each side of the disk; with 256 KiB in each, little memory is ever held.
const BACKLOG: usize = 8;
const PROGRESS_EVERY: Duration = Duration::from_millis(700);
/// How long a server that lives elsewhere now may take to stop here.
const LEAVE_WITHIN: Duration = Duration::from_secs(120);

impl Supervisor {
    pub fn copy(&self, command: CopyCommand, client: Client) {
        let supervisor = self.clone();
        tokio::spawn(async move {
            let request_id = command.request_id;
            let result = supervisor.step(command, client).await;
            supervisor.copy_update(
                request_id,
                match result {
                    Ok(Summary { files, bytes, sent }) => {
                        copy_update::Body::Done(CopyDone { files, bytes, sent_bytes: sent })
                    }
                    Err(error) => copy_update::Body::Error(format!("{error:#}")),
                },
            );
        });
    }

    async fn step(&self, command: CopyCommand, client: Client) -> Result<Summary> {
        let (request, id) = (command.request_id, command.server_id);
        self.data(&id)?;
        match command.op.context("this agent does not know this step; update it")? {
            copy_command::Op::Send(send) if send.live() != LiveCopy::Unspecified => {
                self.send_live(request, id, send, client).await
            }
            copy_command::Op::Send(send) => {
                let _hold = self.hold(&id)?;
                self.send_copy(request, &id, &send, false, client).await
            }
            copy_command::Op::Receive(receive) => {
                let _hold = self.hold(&id)?;
                self.revive(&id);
                self.receive_copy(request, id.clone(), receive.transfer_id, client).await
            }
            copy_command::Op::Adopt(adopt) => {
                let _hold = self.hold(&id)?;
                self.revive(&id);
                self.adopt_copy(id.clone(), adopt).await
            }
            copy_command::Op::Retire(retire) => {
                let RetireServer { epoch, aside } = retire;
                let place = if aside { HomePlace::Aside } else { HomePlace::Spare };
                self.leave(ServerHome { server_id: id, epoch, place: place.into() }).await?;
                Ok(Summary::default())
            }
            copy_command::Op::Drop(drop) => {
                let _hold = self.hold(&id)?;
                let vault = self.inner.vault.clone();
                let server = id.clone();
                tokio::task::spawn_blocking(move || vault.drop(&server, Copy::of(drop.aside))).await??;
                Ok(Summary::default())
            }
        }
    }

    async fn adopt_copy(&self, id: String, AdoptCopy { epoch, aside }: AdoptCopy) -> Result<Summary> {
        ensure!(self.inner.homes.is_current(&id, epoch), "the server lives on another machine now");
        // The answer to an earlier try was lost on the way.
        let settled = self.inner.homes.is_here(&id, epoch) && self.data(&id)?.is_dir();
        if !settled {
            let (vault, server) = (self.inner.vault.clone(), id.clone());
            tokio::task::spawn_blocking(move || vault.adopt(&server, Copy::of(aside))).await??;
            self.inner.homes.learn(&id, epoch, HomePlace::Here)?;
        }
        Ok(Summary::default())
    }

    /// Reads the data of a server that runs, or may start meanwhile: its mark keeps only a second reader away.
    async fn send_live(&self, request: u64, id: String, op: SendCopy, client: Client) -> Result<Summary> {
        let paused = op.live() == LiveCopy::Minecraft;
        ensure!(!paused || self.phase(&id) == Some(ServerPhase::Online), "the server is not running");
        if !lock(&self.inner.reading).insert(id.clone()) {
            bail!("another copy of this server is being made");
        }
        let _reading = Mark { supervisor: self.clone(), id: id.clone(), reading: true };
        if paused {
            self.pause_saving(&id).await?;
        }
        let sent = self.send_copy(request, &id, &op, true, client).await;
        if paused {
            self.resume_saving(&id).await;
        }
        sent
    }

    async fn send_copy(&self, request: u64, id: &str, op: &SendCopy, live: bool, client: Client) -> Result<Summary> {
        let vault = &self.inner.vault;
        vault.prepare(id)?;
        let source = Source {
            data: vault.live(id)?,
            hashes: vault.hashes(id, None)?,
            exclude: op.exclude.clone(),
            installed: self.marker(id)?.exists(),
            live,
        };
        let mut link = connect(client, op.transfer_id.clone()).await?;
        let mut progress = self.progress(request);
        tokio::task::spawn_blocking(move || send(&source, &mut link, &mut progress)).await?
    }

    async fn receive_copy(&self, request: u64, id: String, transfer: String, client: Client) -> Result<Summary> {
        let mut link = connect(client, transfer).await?;
        let mut progress = self.progress(request);
        let vault = self.inner.vault.clone();
        tokio::task::spawn_blocking(move || receive(&vault, &id, &mut link, &mut progress)).await?
    }

    fn progress(&self, request_id: u64) -> impl FnMut(u64, u64) + Send + use<> {
        let supervisor = self.clone();
        let mut last: Option<Instant> = None;
        move |bytes_done, bytes_total| {
            if last.is_some_and(|last| last.elapsed() < PROGRESS_EVERY) {
                return;
            }
            last = Some(Instant::now());
            let progress = CopyProgress { bytes_done, bytes_total };
            supervisor.copy_update(request_id, copy_update::Body::Progress(progress));
        }
    }

    fn copy_update(&self, request_id: u64, body: copy_update::Body) {
        let update = CopyUpdate { request_id, body: Some(body) };
        let _ = self.inner.updates.send(agent_message::Body::CopyUpdate(update));
    }

    /// Follows what control knows about where servers live: one that moved on without this machine is stopped
    /// here and its data put away.
    pub fn homes(&self, homes: ServerHomes) {
        for home in homes.homes {
            let supervisor = self.clone();
            tokio::spawn(async move {
                let id = home.server_id.clone();
                if let Err(error) = supervisor.settle(home).await {
                    log(&format!("server {id}: cannot put its data away: {error:#}"));
                }
            });
        }
    }

    async fn settle(&self, home: ServerHome) -> Result<()> {
        match home.place() {
            HomePlace::Here if self.inner.homes.is_current(&home.server_id, home.epoch) => {
                Ok(self.inner.homes.learn(&home.server_id, home.epoch, HomePlace::Here)?)
            }
            HomePlace::Spare | HomePlace::Aside => self.leave(home).await,
            _ => Ok(()),
        }
    }

    /// Stops the server if it still runs here and puts its data away.
    async fn leave(&self, home: ServerHome) -> Result<()> {
        let id = &home.server_id;
        self.data(id)?;
        if !self.inner.homes.is_current(id, home.epoch) {
            return Ok(());
        }
        // Written first: from here on nothing starts the server here, whatever happens to the data.
        self.inner.homes.learn(id, home.epoch, home.place())?;
        let hold = self.rest(id).await?;
        let copy = Copy::of(home.place() == HomePlace::Aside);
        let (vault, server) = (self.inner.vault.clone(), id.clone());
        let live = self.data(id)?;
        let aside = tokio::task::spawn_blocking(move || {
            let moved = live.is_dir();
            vault.retire(&server, copy)?;
            anyhow::Ok(vault.aside(&server).filter(|_| moved && copy == Copy::Aside))
        });
        let aside = aside.await??;
        drop(hold);
        // What it did here says nothing about where it runs now.
        lock(&self.inner.statuses).remove(id);
        lock(&self.inner.crashes).remove(id);
        if let Some(aside) = aside {
            log(&format!("server {id} lives elsewhere now; its data here is set aside"));
            let _ = self.inner.updates.send(agent_message::Body::SetAside(aside));
        }
        Ok(())
    }

    /// Holds the server once it is at rest, stopping it if need be.
    async fn rest(&self, id: &str) -> Result<Mark> {
        let deadline = Instant::now() + LEAVE_WITHIN;
        let mut asked = false;
        loop {
            match self.hold(id) {
                Ok(hold) => return Ok(hold),
                Err(error) if Instant::now() > deadline => return Err(error),
                Err(_) => {
                    let runs = self.phase(id).is_some_and(|phase| {
                        matches!(phase, ServerPhase::Installing | ServerPhase::Starting | ServerPhase::Online)
                    });
                    if runs && !asked {
                        asked = true;
                        self.stop(id.to_owned(), false);
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    }

    /// Tells the gateway what is set aside here; reading the folders takes a moment, so in its own task.
    pub fn report_asides(&self) {
        let supervisor = self.clone();
        tokio::task::spawn_blocking(move || {
            for aside in supervisor.inner.vault.asides() {
                let _ = supervisor.inner.updates.send(agent_message::Body::SetAside(aside));
            }
        });
    }

    /// Marks the server busy for a step that needs its data at rest.
    fn hold(&self, id: &str) -> Result<Mark> {
        self.claim_server(id)?;
        Ok(Mark { supervisor: self.clone(), id: id.to_owned(), reading: false })
    }
}

/// A server held by a copy; released when dropped.
struct Mark {
    supervisor: Supervisor,
    id: String,
    /// Only read while it runs.
    reading: bool,
}

impl Drop for Mark {
    fn drop(&mut self) {
        let inner = &self.supervisor.inner;
        lock(if self.reading { &inner.reading } else { &inner.backups }).remove(&self.id);
    }
}

/// Joins a transfer at the gateway, which pairs this stream with the other machine's.
async fn connect(mut client: Client, transfer: String) -> Result<Link> {
    let (outbound, frames) = mpsc::channel(BACKLOG);
    outbound.send(TransferFrame { body: Some(Body::Hello(transfer)) }).await?;
    let mut inbound = match client.transfer(ReceiverStream::new(frames)).await {
        Ok(response) => response.into_inner(),
        Err(status) => bail!("the gateway refused the transfer: {}", status.message()),
    };
    let (sender, receiver) = mpsc::channel(BACKLOG);
    tokio::spawn(async move {
        // The end of the stream, or its error, closes the channel, which the link reports.
        while let Ok(Some(frame)) = inbound.message().await {
            if sender.send(frame).await.is_err() {
                return;
            }
        }
    });
    Ok(Link::new(outbound, receiver))
}
