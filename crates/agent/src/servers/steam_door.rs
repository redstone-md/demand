//! The door a game takes to sign in to Steam through its bridge: an HTTP proxy that only the server's own
//! container can reach, on its loopback. Connections to Steam's sign-in servers leave from the bridge's
//! address, all others from this machine as before. See `docs/domains/bridges.md`.

use std::fs::File;
use std::io;
use std::net::{Ipv4Addr, TcpListener as StdListener};
use std::os::fd::AsRawFd;
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use anyhow::{Context, Result};
use demand_agent::bridge::link::{Links, STEAM};
use demand_protocol::v1::ServerSpec;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, copy_bidirectional};
use tokio::net::{TcpListener, TcpStream};

use super::docker::DockerRuntime;
use crate::session::log;

const PORT: u16 = 41_808;
/// Steam's library reads this variable; so do curl and .NET.
const VARIABLE: &str = "https_proxy";
/// A request is one line and a few headers.
const LONGEST_REQUEST: usize = 8 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const DIAL_TIMEOUT: Duration = Duration::from_secs(15);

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
    if runtime.variable(id, VARIABLE).await.ok().flatten() != Some(address()) {
        return;
    }
    match open(runtime, id).await {
        Ok(listener) => serve(listener, id).await,
        Err(error) => log(&format!("server {id}: no way to Steam: {error:#}")),
    }
}

async fn open(runtime: &DockerRuntime, id: &str) -> Result<TcpListener> {
    let process = runtime.process(id).await?;
    let network = File::open(format!("/proc/{process}/ns/net")).context("cannot see the container's network")?;
    // A thread of its own moves into that network and ends there; the socket stays in it.
    let bound = std::thread::spawn(move || -> io::Result<StdListener> {
        // SAFETY: `network` is an open descriptor, and only this thread changes its network.
        if unsafe { libc::setns(network.as_raw_fd(), libc::CLONE_NEWNET) } != 0 {
            return Err(io::Error::last_os_error());
        }
        StdListener::bind((Ipv4Addr::LOCALHOST, PORT))
    });
    let listener = bound.join().map_err(|_| anyhow::anyhow!("the thread failed"))?.context("cannot listen")?;
    listener.set_nonblocking(true)?;
    Ok(TcpListener::from_std(listener)?)
}

async fn serve(listener: TcpListener, id: &str) {
    let mut visits = tokio::task::JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept() => match accepted {
                Ok((visitor, _)) => {
                    let id = id.to_owned();
                    visits.spawn(async move { let _ = pass(visitor, &id).await; });
                }
                Err(_) => tokio::time::sleep(Duration::from_millis(200)).await,
            },
            Some(_) = visits.join_next() => {}
        }
    }
}

/// Answers one `CONNECT host:port` and carries the connection.
async fn pass(mut visitor: TcpStream, id: &str) -> io::Result<()> {
    let _ = visitor.set_nodelay(true);
    let asked = tokio::time::timeout(REQUEST_TIMEOUT, request(&mut visitor)).await??;
    let Some((host, port)) = target(&asked) else {
        return visitor.write_all(b"HTTP/1.1 405 Method Not Allowed\r\nContent-Length: 0\r\n\r\n").await;
    };
    let through = match LINKS.get().filter(|_| host.ends_with(STEAM)) {
        Some(links) => links.leave(id, &host, port).await,
        None => None,
    };
    match through {
        Some(Ok(steam)) => carry(visitor, steam).await,
        Some(Err(_)) => refuse(visitor).await,
        None => match tokio::time::timeout(DIAL_TIMEOUT, TcpStream::connect((host.as_str(), port))).await {
            Ok(Ok(direct)) => carry(visitor, direct).await,
            _ => refuse(visitor).await,
        },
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
}
