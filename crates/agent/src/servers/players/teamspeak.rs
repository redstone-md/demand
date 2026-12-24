//! TeamSpeak 3's ServerQuery over plain TCP. Guests may not see who is online, so it signs in as `serveradmin`.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use demand_protocol::v1::PlayerCount;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Take};
use tokio::net::TcpStream;
use tokio::net::tcp::OwnedReadHalf;

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_SESSION: u64 = 256 * 1024;
const GREETING: &str = "TS3";
const SUCCESS: &str = "error id=0 ";

pub async fn query(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    tokio::time::timeout(TIMEOUT, ask(address, password)).await.context("no answer in time")?
}

async fn ask(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    let stream = TcpStream::connect(address).await.context("cannot reach ServerQuery")?;
    let (read, mut write) = stream.into_split();
    let mut lines = Lines(BufReader::new(read.take(MAX_SESSION)));
    ensure!(lines.next().await? == GREETING, "this is not a ServerQuery port");
    write.write_all(format!("login serveradmin {}\n", escape(password)).as_bytes()).await?;
    lines.answer().await.context("cannot sign in as serveradmin")?;
    write.write_all(b"serverlist\n").await?;
    let servers = lines.answer().await.context("cannot list the virtual servers")?;
    let _ = write.write_all(b"quit\n").await;
    count(&servers)
}

struct Lines(BufReader<Take<OwnedReadHalf>>);

impl Lines {
    /// The next line that is not empty; lines end with `\n\r`.
    async fn next(&mut self) -> Result<String> {
        loop {
            let mut line = Vec::new();
            ensure!(self.0.read_until(b'\n', &mut line).await? > 0, "ServerQuery closed the connection");
            let line = String::from_utf8_lossy(&line).trim_matches(['\r', '\n']).to_owned();
            if !line.is_empty() {
                return Ok(line);
            }
        }
    }

    /// What a command printed before its `error` line, which has to say that it worked.
    async fn answer(&mut self) -> Result<String> {
        let mut text = String::new();
        loop {
            let line = self.next().await?;
            if line.starts_with(SUCCESS) {
                return Ok(text);
            }
            if line.starts_with("error ") {
                bail!("ServerQuery says {line:?}");
            }
            // The greeting has a second line, which comes before the first answer.
            text = line;
        }
    }
}

/// Sums the virtual servers that run; `clientsonline` includes the query clients.
fn count(servers: &str) -> Result<PlayerCount> {
    let mut total = PlayerCount { max: Some(0), ..PlayerCount::default() };
    for server in servers.split('|') {
        let value = |key: &str| server.split(' ').find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='));
        let number =
            |key: &str| value(key).and_then(|text| text.parse::<u32>().ok()).with_context(|| format!("no {key}"));
        if value("virtualserver_status").context("no virtualserver_status")? != "online" {
            continue;
        }
        let queries = number("virtualserver_queryclientsonline")?;
        let clients = number("virtualserver_clientsonline")?;
        total.online += clients.checked_sub(queries).context("more query clients than clients")?;
        total.max = total.max.zip(number("virtualserver_maxclients").ok()).map(|(sum, max)| sum + max);
    }
    Ok(total)
}

/// ServerQuery's escapes for the characters a password may hold.
fn escape(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .map(|c| match c {
            '\\' => "\\\\".to_owned(),
            '/' => "\\/".to_owned(),
            ' ' => "\\s".to_owned(),
            '|' => "\\p".to_owned(),
            c => c.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::*;

    const GREETED: &str = "TS3\n\rWelcome to the TeamSpeak 3 ServerQuery interface, type \"help\" for a list.\n\r";
    const OK: &str = "error id=0 msg=ok\n\r";
    const REFUSED: &str = "error id=520 msg=invalid\\sloginname\\sor\\spassword\n\r";

    /// Answers as server 3.13.9 does, to one sign-in with the password `a b`.
    async fn server(list: &'static str) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let (read, mut write) = stream.into_split();
            let mut read = BufReader::new(read).lines();
            write.write_all(GREETED.as_bytes()).await.unwrap();
            while let Some(line) = read.next_line().await.unwrap() {
                let answer = match line.as_str() {
                    "login serveradmin a\\sb" => OK.to_owned(),
                    "serverlist" => format!("{list}\n\r{OK}"),
                    _ => REFUSED.to_owned(),
                };
                let _ = write.write_all(answer.as_bytes()).await;
            }
        });
        address
    }

    #[tokio::test]
    async fn query_clients_are_not_people() {
        let list = "virtualserver_id=1 virtualserver_status=online virtualserver_clientsonline=3 \
                    virtualserver_queryclientsonline=1 virtualserver_maxclients=32 virtualserver_name=a\\pb|\
                    virtualserver_id=2 virtualserver_status=offline";
        let count = query(server(list).await, "a b").await.unwrap();
        assert_eq!((count.online, count.max), (2, Some(32)));
    }

    #[tokio::test]
    async fn a_wrong_password_or_an_unknown_answer_is_no_count() {
        assert!(query(server("").await, "wrong").await.is_err());
        assert!(query(server("virtualserver_status=online").await, "a b").await.is_err());
    }
}
