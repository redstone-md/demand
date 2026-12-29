//! Questions to agents that wait for an answer, such as file manager operations. Each request has an id
//! the agent echoes; the asker waits on a oneshot with a deadline.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use demand_protocol::v1::{ControlMessage, FileReply, FileRequest, control_message, file_reply, file_request};
use tokio::sync::oneshot;
use voltrs::{Error, Result};

use super::{MachineService, OFFLINE};

/// How long an agent may take to answer.
pub const ANSWER_TIMEOUT: Duration = Duration::from_secs(10);
const LATE: &str = "The machine did not answer in time; try again.";

struct Waiting {
    machine_id: String,
    /// The server whose files the request changes; `None` for one that only reads.
    changes: Option<String>,
    answer: oneshot::Sender<FileReply>,
}

/// Requests sent to agents and not answered yet.
#[derive(Default)]
pub struct Requests {
    next: AtomicU64,
    waiting: Mutex<HashMap<u64, Waiting>>,
}

/// Forgets its request when dropped, whether it was answered, timed out or the asker went away.
struct Ticket<'a> {
    requests: &'a Requests,
    id: u64,
}

impl Drop for Ticket<'_> {
    fn drop(&mut self) {
        self.requests.lock().remove(&self.id);
    }
}

impl Requests {
    fn open(&self, machine_id: &str, changes: Option<&str>) -> (Ticket<'_>, oneshot::Receiver<FileReply>) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (answer, receiver) = oneshot::channel();
        let waiting = Waiting { machine_id: machine_id.to_owned(), changes: changes.map(str::to_owned), answer };
        self.lock().insert(id, waiting);
        (Ticket { requests: self, id }, receiver)
    }

    /// Hands an agent's answer to whoever waits for it. Answers from another machine than the one asked
    /// are dropped, so one agent cannot answer for another.
    fn answer(&self, machine_id: &str, reply: FileReply) {
        let mut waiting = self.lock();
        if waiting.get(&reply.request_id).is_some_and(|request| request.machine_id == machine_id)
            && let Some(request) = waiting.remove(&reply.request_id)
        {
            let _ = request.answer.send(reply);
        }
    }

    /// Fails every request to a machine whose connection ended; their answers cannot come any more.
    pub(super) fn abandon(&self, machine_id: &str) {
        self.lock().retain(|_, request| request.machine_id != machine_id);
    }

    fn changing(&self, server_id: &str) -> bool {
        self.lock().values().any(|request| request.changes.as_deref() == Some(server_id))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<u64, Waiting>> {
        self.waiting.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl MachineService {
    /// Hands the waiting asker an answer the agent of machine `id` sent.
    pub fn file_answered(&self, id: &str, reply: FileReply) {
        self.requests.answer(id, reply);
    }

    /// Runs one file operation on server `server_id` through machine `machine_id`'s agent and waits for
    /// the result. The agent's own refusals come back as `Err` with its message.
    pub async fn file(&self, machine_id: &str, server_id: &str, op: file_request::Op) -> Result<file_reply::Result> {
        self.file_within(machine_id, server_id, op, ANSWER_TIMEOUT).await
    }

    /// Like `file`, for operations that take longer than a usual answer, such as downloads.
    pub async fn file_within(
        &self,
        machine_id: &str,
        server_id: &str,
        op: file_request::Op,
        timeout: Duration,
    ) -> Result<file_reply::Result> {
        let reads = matches!(
            op,
            file_request::Op::List(_)
                | file_request::Op::Read(_)
                | file_request::Op::Hash(_)
                | file_request::Op::Measure(_)
                | file_request::Op::Teamspeak(_)
        );
        if reads {
            return self.ask(machine_id, server_id, op, false, timeout).await;
        }
        self.may_change(server_id)?;
        // Told on both sides of the change: a snapshot that began in between may have missed it.
        self.touched(server_id);
        let answer = self.ask(machine_id, server_id, op, true, timeout).await;
        self.touched(server_id);
        answer
    }

    /// Whether a change of the server's files is still under way on its machine.
    pub fn changing(&self, server_id: &str) -> bool {
        self.requests.changing(server_id)
    }

    async fn ask(
        &self,
        machine_id: &str,
        server_id: &str,
        op: file_request::Op,
        changes: bool,
        timeout: Duration,
    ) -> Result<file_reply::Result> {
        let outbound = self.live.outbound(machine_id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        let (ticket, answer) = self.requests.open(machine_id, changes.then_some(server_id));
        let request = FileRequest { request_id: ticket.id, server_id: server_id.to_owned(), op: Some(op) };
        let message = ControlMessage { body: Some(control_message::Body::FileRequest(request)) };
        outbound.send(Ok(message)).await.map_err(|_| Error::bad_request(OFFLINE))?;
        let reply = match tokio::time::timeout(timeout, answer).await {
            Ok(Ok(reply)) => reply,
            Ok(Err(_)) => return Err(Error::bad_request(OFFLINE)),
            Err(_) => return Err(Error::bad_request(LATE)),
        };
        drop(ticket);
        match reply.result {
            Some(file_reply::Result::Error(message)) => Err(Error::bad_request(message)),
            Some(result) => Ok(result),
            None => Err(Error::bad_request("The agent sent an empty answer; update it.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn answers_reach_only_the_request_of_their_machine() {
        let requests = Requests::default();
        let (ticket, answer) = requests.open("m1", None);
        let reply = FileReply { request_id: ticket.id, result: Some(file_reply::Result::Done(true)) };
        requests.answer("m2", reply.clone());
        assert_eq!(requests.lock().len(), 1);
        requests.answer("m1", reply.clone());
        assert_eq!(answer.await.unwrap(), reply);

        let (ticket, answer) = requests.open("m1", None);
        requests.abandon("m1");
        assert!(answer.await.is_err());
        drop(ticket);
        let (ticket, _answer) = requests.open("m1", None);
        drop(ticket);
        assert!(requests.lock().is_empty());

        let (ticket, _answer) = requests.open("m1", Some("s1"));
        assert!(requests.changing("s1") && !requests.changing("s2"));
        drop(ticket);
        assert!(!requests.changing("s1"));
    }
}
