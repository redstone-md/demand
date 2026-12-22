//! One copy between two machines: both agents are asked at once, the gateway pairs their streams, and one that
//! breaks off with a connection is tried again, which goes on where it was.

use std::time::Duration;

use demand_protocol::TRANSFER_LOST;
use demand_protocol::v1::{CopyDone, LiveCopy, ReceiveCopy, SendCopy, copy_command, copy_update};
use voltrs::{Error, Result, log};

use super::MoveService;
use crate::machines::application::CopyStream;

/// How often a copy that broke off is taken up again.
const TRIES: u32 = 6;
/// How long both machines may take to come back for that.
const RECONNECT: Duration = Duration::from_secs(5 * 60);
/// How long a machine may take to let go of a transfer that ended.
const SETTLE: Duration = Duration::from_secs(20);

enum Broken {
    /// The connection went; the copy can go on.
    Lost,
    Refused(Error),
}

impl From<Error> for Broken {
    fn from(error: Error) -> Self {
        Self::Refused(error)
    }
}

impl Broken {
    fn of(message: String) -> Self {
        if message.contains(TRANSFER_LOST) { Self::Lost } else { Self::Refused(Error::bad_request(message)) }
    }
}

impl MoveService {
    /// Copies the server's data from machine `from` to `to`, where it is kept as the spare; `report` hears how far
    /// it is, in bytes done and in all.
    pub(super) async fn copy(
        &self,
        server_id: &str,
        (from, to): (&str, &str),
        live: LiveCopy,
        report: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> Result<CopyDone> {
        for attempt in 1..=TRIES {
            match self.attempt(server_id, (from, to), live, report).await {
                Ok(done) => return Ok(done),
                Err(Broken::Refused(error)) => return Err(error),
                Err(Broken::Lost) => {
                    log::info(&format!("server {server_id}: copy broke off, attempt {attempt}"));
                    let machines = self.machines()?;
                    machines.wait_connected(from, RECONNECT).await?;
                    machines.wait_connected(to, RECONNECT).await?;
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
        Err(Error::bad_request("The connection between the machines keeps breaking off. Try again later."))
    }

    async fn attempt(
        &self,
        server_id: &str,
        (from, to): (&str, &str),
        live: LiveCopy,
        report: &(dyn Fn(u64, u64) + Send + Sync),
    ) -> std::result::Result<CopyDone, Broken> {
        let machines = self.machines()?;
        // Neither sleeps nor is deleted under the copy.
        let _awake = (machines.hold(from), machines.hold(to));
        let transfer = machines.open_transfer(from, to);
        let transfer_id = transfer.id.clone();
        let receive = copy_command::Op::Receive(ReceiveCopy { transfer_id: transfer_id.clone() });
        let send = copy_command::Op::Send(SendCopy { transfer_id, exclude: Vec::new(), live: live.into() });
        let mut receiver = machines.copy_step(to, server_id, receive).await.map_err(|_| Broken::Lost)?;
        let mut sender = machines.copy_step(from, server_id, send).await.map_err(|_| Broken::Lost)?;
        let mut sent = false;
        let ended = loop {
            tokio::select! {
                update = receiver.recv() => match update {
                    Some(copy_update::Body::Progress(progress)) => report(progress.bytes_done, progress.bytes_total),
                    Some(copy_update::Body::Done(done)) => break Ok(done),
                    Some(copy_update::Body::Error(message)) => break Err(Broken::of(message)),
                    None => break Err(Broken::Lost),
                },
                update = sender.recv(), if !sent => match update {
                    Some(copy_update::Body::Progress(_)) => {}
                    // The receiver's word counts: only it knows that the copy is whole.
                    Some(copy_update::Body::Done(_)) => sent = true,
                    Some(copy_update::Body::Error(message)) => break Err(Broken::of(message)),
                    None => break Err(Broken::Lost),
                },
            }
        };
        if ended.is_err() {
            // Cuts off whoever still waits for the other, so neither holds the server when this is tried again.
            drop(transfer);
            // The first to end may only have lost the other side, which knows why.
            let (receiver, sender) = tokio::join!(last_word(receiver), last_word(sender));
            let reasons = [receiver, sender].into_iter().flatten().map(Broken::of);
            let refused = reasons.into_iter().find(|reason| matches!(reason, Broken::Refused(_)));
            return Err(match (ended, refused) {
                (Err(Broken::Lost), Some(refused)) => refused,
                (Err(broken), _) => broken,
                (Ok(_), _) => Broken::Lost,
            });
        }
        if !sent {
            let _ = last_word(sender).await;
        }
        ended
    }
}

/// Waits until a machine is through with its step, and returns why it failed, if it did.
async fn last_word(mut stream: CopyStream) -> Option<String> {
    let ended = async {
        loop {
            match stream.recv().await {
                Some(copy_update::Body::Progress(_)) => {}
                Some(copy_update::Body::Error(message)) => return Some(message),
                Some(copy_update::Body::Done(_)) | None => return None,
            }
        }
    };
    tokio::time::timeout(SETTLE, ended).await.ok().flatten()
}
