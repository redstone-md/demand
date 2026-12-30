//! The way out through the bridge, for games that sign in to Steam. A player's ticket names the address they
//! joined, the bridge's, and Steam refuses it when it sees the server at another one. So the game machine opens
//! a stream, and the bridge connects it to Steam from its own address. It leads nowhere else.

use std::io;
use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

use super::hub::{LinkHub, LinkStream};
use super::wire::{ACCEPTED, Leaving, REFUSED};

/// The domain of the servers that Steam's clients and game servers sign in at.
pub const STEAM: &str = ".steamserver.net";
/// Connections to Steam at a time over one link; a server holds one or two.
pub(super) const PER_LINK: usize = 64;
const DIAL_TIMEOUT: Duration = Duration::from_secs(8);

/// Serves one stream of the game machine with the certificate `host_sha256`.
pub(super) async fn serve(mut stream: LinkStream, hub: LinkHub, host_sha256: String) {
    let Ok(Ok(leaving)) = tokio::time::timeout(DIAL_TIMEOUT, Leaving::read(&mut stream)).await else { return };
    let allowed = hub.serves(&host_sha256, &leaving.server_id) && leaving.host.ends_with(STEAM);
    let dialled = match allowed {
        true => tokio::time::timeout(DIAL_TIMEOUT, dial(&leaving)).await.unwrap_or(Err(io::ErrorKind::TimedOut.into())),
        false => Err(io::ErrorKind::PermissionDenied.into()),
    };
    let Ok(mut steam) = dialled else {
        let _ = stream.write_all(&[REFUSED]).await;
        let _ = stream.shutdown().await;
        return;
    };
    if stream.write_all(&[ACCEPTED]).await.is_ok() {
        let _ = tokio::io::copy_bidirectional(&mut stream, &mut steam).await;
    }
}

/// Over IPv4, since players join the bridge there.
async fn dial(leaving: &Leaving) -> io::Result<TcpStream> {
    let found = tokio::net::lookup_host((leaving.host.as_str(), leaving.port)).await?;
    let addresses: Vec<SocketAddr> = found.filter(SocketAddr::is_ipv4).collect();
    let stream = TcpStream::connect(addresses.as_slice()).await?;
    stream.set_nodelay(true)?;
    Ok(stream)
}
