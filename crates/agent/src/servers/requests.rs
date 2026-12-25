//! The control plane's file requests: each runs beside the session and is answered by its id.

use demand_protocol::v1::{FileReply, FileRequest, agent_message, file_reply, file_request};

use super::browse::run;
use super::{Supervisor, fetch, trees};

impl Supervisor {
    /// Runs one file manager operation in the server's data directory and sends the answer back.
    pub fn file(&self, request: FileRequest) {
        let supervisor = self.clone();
        let (id, data) = (request.request_id, self.data(&request.server_id));
        match (data, request.op) {
            // Downloads wait on the network, so they run on the runtime rather than a blocking thread.
            (Ok(data), Some(file_request::Op::Download(download))) => {
                tokio::spawn(async move { supervisor.answer(id, fetch::download(data, download).await) });
            }
            (Ok(_), Some(file_request::Op::Teamspeak(ask))) => {
                let server = request.server_id;
                tokio::spawn(async move { supervisor.answer(id, supervisor.ask_teamspeak(&server, ask).await) });
            }
            (Ok(data), Some(file_request::Op::Unpack(archive))) => {
                tokio::spawn(async move { supervisor.answer(id, trees::unpack(data, archive).await) });
            }
            (Ok(data), Some(file_request::Op::Move(moves))) => {
                let server = request.server_id;
                tokio::task::spawn_blocking(move || {
                    // A start or a backup that ran meanwhile would see half of the moves.
                    let result = match supervisor.reserve(&server) {
                        Ok(_reserved) => run(&data, file_request::Op::Move(moves)),
                        Err(error) => file_reply::Result::Error(format!("{error:#}")),
                    };
                    supervisor.answer(id, result);
                });
            }
            (Ok(data), Some(op)) => {
                tokio::task::spawn_blocking(move || supervisor.answer(id, run(&data, op)));
            }
            (Err(error), _) => self.answer(id, file_reply::Result::Error(format!("{error:#}"))),
            (_, None) => self.answer(id, file_reply::Result::Error("unknown file operation".into())),
        }
    }

    fn answer(&self, request_id: u64, result: file_reply::Result) {
        let reply = FileReply { request_id, result: Some(result) };
        let _ = self.inner.updates.send(agent_message::Body::FileReply(reply));
    }
}
