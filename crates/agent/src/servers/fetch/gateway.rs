//! Files the control plane holds itself, such as uploaded modpacks. They come through the gateway connection, so a
//! machine needs no way to the panel's website.

use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use bytes::Bytes;
use demand_protocol::GATEWAY_FILE;
use demand_protocol::v1::FetchFile;
use demand_protocol::v1::gateway_client::GatewayClient;
use futures_util::{Stream, StreamExt};
use reqwest::Url;
use tonic::transport::Channel;

use super::failed;

/// A connection that sends nothing for this long is dead.
const SILENCE: Duration = Duration::from_secs(60);

static GATEWAY: Mutex<Option<GatewayClient<Channel>>> = Mutex::new(None);

/// Downloads use this connection from now on.
pub fn reach(client: GatewayClient<Channel>) {
    *GATEWAY.lock().unwrap_or_else(PoisonError::into_inner) = Some(client);
}

/// The digest `url` names a file of the gateway by.
pub(super) fn file(url: &Url) -> Option<String> {
    let sha512 = url.as_str().strip_prefix(GATEWAY_FILE)?;
    (sha512.len() == 128 && sha512.bytes().all(|b| b.is_ascii_hexdigit())).then(|| sha512.to_owned())
}

pub(super) async fn stream(sha512: String) -> Result<impl Stream<Item = Result<Bytes, String>> + Unpin, String> {
    let client = GATEWAY.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let mut client = client.ok_or("The gateway is not connected.")?;
    let chunks = client.fetch(FetchFile { sha512 }).await.map_err(|status| failed(status.message()))?.into_inner();
    let chunks = tokio_stream::StreamExt::timeout(chunks, SILENCE);
    Ok(Box::pin(chunks.map(|chunk| match chunk {
        Ok(Ok(chunk)) => Ok(Bytes::from(chunk.data)),
        Ok(Err(status)) => Err(failed(status.message())),
        Err(_) => Err(failed("the gateway stopped answering")),
    })))
}
