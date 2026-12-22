//! Pairing the two machines of a copy at the gateway. Each opens its own stream; what one sends goes to the other
//! through a short channel, so a slow receiver holds the sender back and nothing piles up here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use demand_protocol::v1::TransferFrame;
use tokio::sync::{mpsc, watch};

use super::MachineService;

/// Frames on their way in each direction; a frame holds 256 KiB at most.
const IN_FLIGHT: usize = 4;

/// One machine's end: what it sends goes to `outbound`, what it gets comes from `inbound`.
pub struct TransferSide {
    pub outbound: mpsc::Sender<TransferFrame>,
    pub inbound: mpsc::Receiver<TransferFrame>,
    /// Closed when the transfer is called off.
    pub open: watch::Receiver<()>,
}

struct Waiting {
    machine_id: String,
    side: TransferSide,
}

/// The sides no machine has taken yet, by transfer id.
#[derive(Clone, Default)]
pub struct Transfers {
    waiting: Arc<Mutex<HashMap<String, Vec<Waiting>>>>,
}

/// An open transfer; dropping it cuts both machines off.
pub struct Transfer {
    pub id: String,
    transfers: Transfers,
    _open: watch::Sender<()>,
}

impl Drop for Transfer {
    fn drop(&mut self) {
        self.transfers.lock().remove(&self.id);
    }
}

impl Transfers {
    fn open(&self, from: &str, to: &str) -> Transfer {
        let id = uuid::Uuid::new_v4().to_string();
        let (open, closed) = watch::channel(());
        let (forth, forth_in) = mpsc::channel(IN_FLIGHT);
        let (back, back_in) = mpsc::channel(IN_FLIGHT);
        let side = |machine: &str, outbound, inbound| Waiting {
            machine_id: machine.to_owned(),
            side: TransferSide { outbound, inbound, open: closed.clone() },
        };
        self.lock().insert(id.clone(), vec![side(from, forth, back_in), side(to, back, forth_in)]);
        Transfer { id, transfers: self.clone(), _open: open }
    }

    fn join(&self, machine_id: &str, id: &str) -> Option<TransferSide> {
        let mut waiting = self.lock();
        let sides = waiting.get_mut(id)?;
        let at = sides.iter().position(|side| side.machine_id == machine_id)?;
        Some(sides.swap_remove(at).side)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<Waiting>>> {
        self.waiting.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MachineService {
    /// Lets machine `from` send a copy to machine `to` until the returned transfer is dropped.
    pub fn open_transfer(&self, from: &str, to: &str) -> Transfer {
        self.transfers.open(from, to)
    }

    /// Machine `id` came for its side of `transfer`; `None` when it is not one of the two, or came already.
    pub fn join_transfer(&self, id: &str, transfer: &str) -> Option<TransferSide> {
        self.transfers.join(id, transfer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_the_two_named_machines_are_paired_and_an_ended_transfer_cuts_them_off() {
        let transfers = Transfers::default();
        let transfer = transfers.open("a", "b");
        assert!(transfers.join("c", &transfer.id).is_none());
        let a = transfers.join("a", &transfer.id).unwrap();
        assert!(transfers.join("a", &transfer.id).is_none(), "a side is taken once");
        let mut b = transfers.join("b", &transfer.id).unwrap();
        a.outbound.send(TransferFrame::default()).await.unwrap();
        assert!(b.inbound.recv().await.is_some());
        drop(transfer);
        assert!(b.open.changed().await.is_err());
    }
}
