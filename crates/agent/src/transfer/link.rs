//! One machine's end of a transfer, used from a blocking thread. The channels are short, so a slow disk or
//! network holds the other side back instead of filling memory.

use anyhow::{Result, bail};
use demand_protocol::TRANSFER_LOST;
use demand_protocol::v1::TransferFrame;
use demand_protocol::v1::transfer_frame::Body;
use tokio::sync::mpsc;

pub struct Link {
    outbound: mpsc::Sender<TransferFrame>,
    inbound: mpsc::Receiver<TransferFrame>,
}

impl Link {
    pub fn new(outbound: mpsc::Sender<TransferFrame>, inbound: mpsc::Receiver<TransferFrame>) -> Self {
        Self { outbound, inbound }
    }

    pub(super) fn send(&self, body: Body) -> Result<()> {
        let sent = self.outbound.blocking_send(TransferFrame { body: Some(body) });
        sent.map_err(|_| anyhow::anyhow!(TRANSFER_LOST))
    }

    /// The other side's next frame; its giving up is an error here too.
    pub(super) fn next(&mut self) -> Result<Body> {
        match self.inbound.blocking_recv().and_then(|frame| frame.body) {
            Some(Body::Abort(reason)) => bail!("the other machine gave up: {reason}"),
            Some(body) => Ok(body),
            None => bail!(TRANSFER_LOST),
        }
    }

    /// Tells the other side why this one stops; it may be gone already.
    pub(super) fn abort(&self, reason: &str) {
        let _ = self.outbound.try_send(TransferFrame { body: Some(Body::Abort(reason.to_owned())) });
    }
}

/// A frame the protocol does not allow at this point.
pub(super) fn unexpected<T>() -> Result<T> {
    bail!("the other machine sent something unexpected; update its agent")
}
