//! Start requests for sleeping servers, sent to control by the gateway session. A player retrying, or a
//! client that opens several connections, asks once: control limits starts too, but needs not hear each.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio::sync::mpsc;

/// One request per server in this span; short, since a player may join again right after the server stopped.
const QUIET: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct Wake {
    sender: mpsc::UnboundedSender<String>,
    last: Arc<Mutex<HashMap<String, Instant>>>,
}

impl Wake {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<String>) {
        let (sender, receiver) = mpsc::unbounded_channel();
        (Self { sender, last: Arc::default() }, receiver)
    }

    /// Asks control to start the server, unless this bridge asked moments ago.
    pub fn request(&self, server_id: &str) {
        let now = Instant::now();
        let mut last = self.last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        last.retain(|_, at| now.duration_since(*at) < QUIET);
        if last.contains_key(server_id) {
            return;
        }
        last.insert(server_id.to_owned(), now);
        let _ = self.sender.send(server_id.to_owned());
    }
}
