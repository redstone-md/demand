//! Files of the panel sent to agents in chunks.

use std::pin::Pin;

use demand_protocol::v1::FileChunk;
use tokio::io::AsyncReadExt;
use tokio::sync::mpsc;
use tokio_stream::Stream;
use tokio_stream::wrappers::ReceiverStream;
use tonic::Status;

use crate::machines::application::MachineService;

const CHUNK: usize = 256 * 1024;
/// Chunks read ahead of a slow machine.
const AHEAD: usize = 4;

pub type Chunks = Pin<Box<dyn Stream<Item = Result<FileChunk, Status>> + Send>>;

pub async fn send(machines: &MachineService, sha512: &str) -> Result<Chunks, Status> {
    let gone = || Status::not_found("the panel does not have this file any more; upload it again");
    let path = machines.shared_file(sha512).ok_or_else(gone)?;
    let mut file = tokio::fs::File::open(path).await.map_err(|_| gone())?;
    let (chunks, receiver) = mpsc::channel(AHEAD);
    tokio::spawn(async move {
        loop {
            let mut data = Vec::with_capacity(CHUNK);
            let read = (&mut file).take(CHUNK as u64).read_to_end(&mut data).await;
            let chunk = match read {
                Ok(0) => break,
                Ok(_) => Ok(FileChunk { data }),
                Err(error) => Err(Status::internal(format!("the panel cannot read the file: {error}"))),
            };
            let last = chunk.is_err();
            // A machine that hung up closes the channel.
            if chunks.send(chunk).await.is_err() || last {
                break;
            }
        }
    });
    Ok(Box::pin(ReceiverStream::new(receiver)))
}
