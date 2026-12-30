//! The door a game takes to sign in to Steam through its bridge: an HTTP proxy that only the server's own
//! container can reach, on its loopback. Connections to Steam's sign-in servers leave from the bridge's
//! address. All others are made inside the container's own network, so the door reaches nothing that the
//! server could not reach without it. See `docs/domains/bridges.md`.

use std::fs::File;
use std::io;
use std::net::{Ipv4Addr, SocketAddr, TcpListener as StdListener, TcpStream as StdStream};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use demand_agent::bridge::link::{Links, STEAM};
use demand_protocol::v1::ServerSpec;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream, lookup_host};
use tokio::sync::oneshot;
use tokio_yamux::StreamHandle;

use super::docker::DockerRuntime;
use crate::session::log;

const PORT: u16 = 41_808;
/// Steam's library reads this variable; so do curl and .NET.
const VARIABLE: &str = "https_proxy";
/// A request is one line and a few headers.
const LONGEST_REQUEST: usize = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const DIAL_TIMEOUT: Duration = Duration::from_secs(8);
/// Connections at a time; more wait their turn.
const MOST_VISITS: usize = 128;
/// The control server starts a server a moment before it names the server's bridge.
const BRIDGE_WAIT: Duration = Duration::from_secs(5);

static LINKS: OnceLock<Arc<Links>> = OnceLock::new();

/// Sets the links that lead to bridges.
pub fn lead_to(links: Arc<Links>) {
    let _ = LINKS.set(links);
}

fn address() -> String {
    format!("http://127.0.0.1:{PORT}")
}

/// Points a server that is to use the door at it, unless its owner set a proxy or this agent cannot open one:
/// in a container of its own it does not see the server's.
pub(super) fn show(spec: &ServerSpec, env: &mut Vec<String>) {
    let set = env.iter().any(|pair| pair.to_ascii_lowercase().starts_with("https_proxy="));
    let contained = ["/.dockerenv", "/run/.containerenv"].iter().any(|mark| Path::new(mark).exists());
    if spec.steam_through_bridge && !set && !contained {
        env.push(format!("{VARIABLE}={}", address()));
        env.push("no_proxy=localhost,127.0.0.1".into());
    }
}

/// Keeps the door of a running server open until the task is dropped, if it was started with one.
pub(super) async fn keep(runtime: &DockerRuntime, id: &str) {
    let mut wait = Duration::from_secs(1);
    let (listener, network) = loop {
        let opened = match runtime.variable(id, VARIABLE).await {
            Ok(value) if value != Some(address()) => return,
            Ok(_) => open(runtime, id).await,
            Err(error) => Err(error),
        };
        match opened {
            Ok(opened) => break opened,
            // The server has no other way out, so this is tried for as long as it runs.
            Err(error) => log(&format!("server {id}: no way to Steam: {error:#}")),
        }
        tokio::time::sleep(wait).await;
        wait = (wait * 2).min(Duration::from_secs(60));
    };
    serve(listener, &network, id).await;
}

async fn open(runtime: &DockerRuntime, id: &str) -> Result<(TcpListener, Arc<File>)> {
    let process = runtime.process(id).await?;
    let network = File::open(format!("/proc/{process}/ns/net")).context("cannot see the container's network")?;
    let network = Arc::new(network);
    let bound = inside(&network, || StdListener::bind((Ipv4Addr::LOCALHOST, PORT))).await;
    let listener = bound.context("cannot listen")?;
    listener.set_nonblocking(true)?;
    Ok((TcpListener::from_std(listener)?, network))
}

/// Runs `work` in a container's network, on a thread of its own that ends there; a socket it makes stays in it.
async fn inside<T: Send + 'static>(
    network: &Arc<File>,
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> io::Result<T> {
    let network = network.clone();
    let (done, result) = oneshot::channel();
    std::thread::Builder::new().spawn(move || {
        // SAFETY: `network` is an open descriptor, and only this thread changes its network.
        let entered = match unsafe { libc::setns(network.as_raw_fd(), libc::CLONE_NEWNET) } {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        };
        let _ = done.send(entered.and_then(|()| work()));
    })?;
    result.await.unwrap_or_else(|_| Err(io::Error::other("the thread failed")))
}

/// Connects as a process in the container would.
async fn dial(network: &Arc<File>, host: &str, port: u16) -> io::Result<TcpStream> {
    let found = tokio::time::timeout(DIAL_TIMEOUT, lookup_host((host, port))).await??;
    let addresses: Vec<SocketAddr> = found.collect();
    let stream = inside(network, move || connect(&addresses)).await?;
    stream.set_nonblocking(true)?;
    TcpStream::from_std(stream)
}

fn connect(addresses: &[SocketAddr]) -> io::Result<StdStream> {
    let deadline = Instant::now() + DIAL_TIMEOUT;
    let mut failure = io::Error::from(io::ErrorKind::NotFound);
    for address in addresses {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        match StdStream::connect_timeout(address, left) {
            Ok(stream) => return Ok(stream),
            Err(error) => failure = error,
        }
    }
    Err(failure)
}

async fn serve(listener: TcpListener, network: &Arc<File>, id: &str) {
    let mut visits = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept(), if visits.len() < MOST_VISITS => match accepted {
                Ok((visitor, _)) => {
                    let (id, network) = (id.to_owned(), network.clone());
                    visits.spawn(async move { let _ = pass(visitor, &network, &id).await; });
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
            },
            Some(_) = visits.join_next() => {}
        }
    }
}

/// Answers one `CONNECT host:port` and carries the connection.
async fn pass(mut visitor: TcpStream, network: &Arc<File>, id: &str) -> io::Result<()> {
    let _ = visitor.set_nodelay(true);
    let asked = tokio::time::timeout(REQUEST_TIMEOUT, request(&mut visitor)).await??;
    let Some((host, port)) = target(&asked) else {
        return visitor.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n").await;
    };
    let through = match LINKS.get().filter(|_| host.ends_with(STEAM)) {
        Some(links) => leave(links, id, &host, port).await,
        None => None,
    };
    match through {
        Some(Ok(steam)) => carry(visitor, steam).await,
        Some(Err(_)) => refuse(visitor).await,
        None => match dial(network, &host, port).await {
            Ok(direct) => carry(visitor, direct).await,
            Err(_) => refuse(visitor).await,
        },
    }
}

/// `None` when the server has no bridge on another machine any more, so that players join it at this one.
async fn leave(links: &Links, id: &str, host: &str, port: u16) -> Option<io::Result<StreamHandle>> {
    let deadline = Instant::now() + BRIDGE_WAIT;
    loop {
        let through = links.leave(id, host, port).await;
        if through.is_some() || Instant::now() >= deadline {
            return through;
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}

async fn carry<S: AsyncRead + AsyncWrite + Unpin>(mut visitor: TcpStream, mut remote: S) -> io::Result<()> {
    visitor.write_all(b"HTTP/1.1 200 Connection established\r\n\r\n").await?;
    copy_bidirectional(&mut visitor, &mut remote).await.map(|_| ())
}

async fn refuse(mut visitor: TcpStream) -> io::Result<()> {
    visitor.write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n").await
}

/// The head of the request, read byte by byte so nothing after it is taken.
async fn request(visitor: &mut TcpStream) -> io::Result<String> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() == LONGEST_REQUEST {
            return Err(io::ErrorKind::InvalidData.into());
        }
        head.push(visitor.read_u8().await?);
    }
    Ok(String::from_utf8_lossy(&head).into_owned())
}

fn target(request: &str) -> Option<(String, u16)> {
    let (host, port) = request.strip_prefix("CONNECT ")?.split_whitespace().next()?.rsplit_once(':')?;
    let host = host.trim_start_matches('[').trim_end_matches(']').to_ascii_lowercase();
    Some((host, port.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_names_its_target() {
        let read = |line: &str| target(&format!("{line} HTTP/1.1\r\nHost: x\r\n\r\n"));
        assert_eq!(read("CONNECT CMP1-fra1.steamserver.net:443"), Some(("cmp1-fra1.steamserver.net".into(), 443)));
        assert_eq!(read("CONNECT [::1]:80"), Some(("::1".into(), 80)));
        assert_eq!(read("GET http://example.com/"), None);
    }

    #[test]
    fn the_owners_own_proxy_stays() {
        let spec = ServerSpec { steam_through_bridge: true, ..ServerSpec::default() };
        let mut env = vec!["HTTPS_PROXY=http://10.0.0.1:3128".to_owned()];
        show(&spec, &mut env);
        assert_eq!(env.len(), 1);
    }
    /// Run as root: `cargo test -p demand-agent steam_door -- --ignored`.
    #[tokio::test]
    #[ignore = "makes a network namespace, which only root may"]
    async fn the_machines_own_services_stay_out_of_reach() {
        let service = StdListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = service.local_addr().unwrap().port();
        let here = Arc::new(File::open("/proc/self/ns/net").unwrap());
        let container = std::thread::spawn(|| {
            // SAFETY: only this thread leaves the machine's network.
            assert_eq!(unsafe { libc::unshare(libc::CLONE_NEWNET) }, 0);
            Arc::new(File::open("/proc/thread-self/ns/net").unwrap())
        });
        let container = container.join().unwrap();
        assert!(dial(&here, "127.0.0.1", port).await.is_ok());
        assert!(dial(&container, "127.0.0.1", port).await.is_err());
    }
}
