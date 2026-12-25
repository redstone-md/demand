//! TeamSpeak 3's ServerQuery over plain TCP. Guests may not see who is online, so it signs in as `serveradmin`.
//! Demand's voice tab runs its commands through it too.

use std::net::SocketAddr;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use demand_protocol::v1::PlayerCount;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, Take};
use tokio::net::TcpStream;
use tokio::net::tcp::{OwnedReadHalf, OwnedWriteHalf};

const TIMEOUT: Duration = Duration::from_secs(5);
const MAX_SESSION: u64 = 1024 * 1024;
const GREETING: &str = "TS3";
const SUCCESS: &str = "error id=0 ";
/// The answer to a list with nothing in it.
const EMPTY: &str = "error id=1281 ";

pub async fn query(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    tokio::time::timeout(TIMEOUT, ask(address, password)).await.context("no answer in time")?
}

async fn ask(address: SocketAddr, password: &str) -> Result<PlayerCount> {
    let mut session = Session::open(address, password).await?;
    let servers = session.command("serverlist").await.context("cannot list the virtual servers")?;
    let mut total = count(&servers)?;
    // Several virtual servers in one container are rare; only their numbers are shown.
    if let (true, Some(id)) = (total.online > 0 && !servers.contains('|'), value(&servers, "virtualserver_id")) {
        session.command(&format!("use sid={id}")).await?;
        total.names = names(&session.command("clientlist").await?);
    }
    session.close().await;
    Ok(total)
}

/// The people of a `clientlist`, without the query clients.
fn names(clients: &str) -> Vec<String> {
    let people = clients.split('|').filter(|client| value(client, "client_type") == Some("0"));
    let mut names: Vec<_> = people.filter_map(|client| value(client, "client_nickname")).map(unescape).collect();
    names.sort_by_cached_key(|name| name.to_lowercase());
    names
}

/// The value of `key` in one row, still escaped.
fn value<'a>(row: &'a str, key: &str) -> Option<&'a str> {
    row.split(' ').find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
}

/// TeamSpeak bans whoever sends more than 10 commands in 3 seconds, which adding a set of channels does. Only the
/// agent reaches the query port, so the limit protects nothing.
const NO_FLOOD_LIMIT: &str =
    "instanceedit serverinstance_serverquery_flood_commands=1000 serverinstance_serverquery_flood_time=1";

/// Runs `commands` on the virtual server at `voice_port` and returns what each printed.
pub async fn run(address: SocketAddr, password: &str, voice_port: u32, commands: &[String]) -> Result<Vec<String>> {
    ensure!(!commands.iter().any(|command| command.contains(['\n', '\r'])), "a command is one line");
    let work = async {
        let mut session = Session::open(address, password).await?;
        session.command(NO_FLOOD_LIMIT).await?;
        session.command(&format!("use port={voice_port}")).await?;
        let mut answers = Vec::with_capacity(commands.len());
        for command in commands {
            answers.push(session.command(command).await?);
        }
        session.close().await;
        Ok(answers)
    };
    tokio::time::timeout(TIMEOUT, work).await.context("no answer in time")?
}

/// A ServerQuery session signed in as `serveradmin`.
struct Session {
    read: BufReader<Take<OwnedReadHalf>>,
    write: OwnedWriteHalf,
}

impl Session {
    async fn open(address: SocketAddr, password: &str) -> Result<Self> {
        let stream = TcpStream::connect(address).await.context("cannot reach ServerQuery")?;
        let (read, write) = stream.into_split();
        let mut session = Self { read: BufReader::new(read.take(MAX_SESSION)), write };
        ensure!(session.next().await? == GREETING, "this is not a ServerQuery port");
        let login = format!("login serveradmin {}", escape(password));
        session.command(&login).await.context("cannot sign in as serveradmin")?;
        Ok(session)
    }

    async fn command(&mut self, command: &str) -> Result<String> {
        self.write.write_all(format!("{command}\n").as_bytes()).await?;
        self.answer().await
    }

    async fn close(mut self) {
        let _ = self.write.write_all(b"quit\n").await;
    }

    /// The next line that is not empty; lines end with `\n\r`.
    async fn next(&mut self) -> Result<String> {
        loop {
            let mut line = Vec::new();
            ensure!(self.read.read_until(b'\n', &mut line).await? > 0, "ServerQuery closed the connection");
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
            if line.starts_with(SUCCESS) || line.starts_with(EMPTY) {
                return Ok(text);
            }
            if line.starts_with("error ") {
                let reason = line.split(' ').find_map(|pair| pair.strip_prefix("msg=")).unwrap_or(&line);
                bail!("TeamSpeak says: {}", reason.replace("\\s", " "));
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
        let number = |key: &str| {
            value(server, key).and_then(|text| text.parse::<u32>().ok()).with_context(|| format!("no {key}"))
        };
        if value(server, "virtualserver_status").context("no virtualserver_status")? != "online" {
            continue;
        }
        let queries = number("virtualserver_queryclientsonline")?;
        let clients = number("virtualserver_clientsonline")?;
        total.online += clients.checked_sub(queries).context("more query clients than clients")?;
        total.max = total.max.zip(number("virtualserver_maxclients").ok()).map(|(sum, max)| sum + max);
    }
    Ok(total)
}

fn unescape(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(char) = chars.next() {
        match (char, char == '\\') {
            (_, true) => match chars.next() {
                Some('s') => plain.push(' '),
                Some('p') => plain.push('|'),
                Some(other @ ('\\' | '/')) => plain.push(other),
                _ => {}
            },
            (char, false) => plain.push(char),
        }
    }
    plain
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
    const PEOPLE: &str = "clid=1 client_nickname=serveradmin client_type=1|clid=2 client_nickname=Zoe client_type=0|\
                          clid=3 client_nickname=a\\sb\\p client_type=0";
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
                    NO_FLOOD_LIMIT | "use port=9987" | "use sid=1" => OK.to_owned(),
                    "clientlist" => format!("{PEOPLE}\n\r{OK}"),
                    "banlist" => "error id=1281 msg=database\\sempty\\sresult\\sset\n\r".to_owned(),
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
                    virtualserver_queryclientsonline=1 virtualserver_maxclients=32 virtualserver_name=a\\pb";
        let count = query(server(list).await, "a b").await.unwrap();
        assert_eq!((count.online, count.max), (2, Some(32)));
        assert_eq!(count.names, ["a b|", "Zoe"]);
    }

    #[tokio::test]
    async fn a_wrong_password_or_an_unknown_answer_is_no_count() {
        assert!(query(server("").await, "wrong").await.is_err());
        assert!(query(server("virtualserver_status=online").await, "a b").await.is_err());
    }

    #[tokio::test]
    async fn commands_run_until_one_is_refused() {
        let run = async |commands: &[&str]| {
            let commands: Vec<_> = commands.iter().map(ToString::to_string).collect();
            run(server("virtualserver_id=1").await, "a b", 9987, &commands).await
        };
        assert_eq!(
            run(&["serverlist", "banlist", "serverlist"]).await.unwrap(),
            ["virtualserver_id=1", "", "virtualserver_id=1"]
        );
        let error = run(&["nonsense", "serverlist"]).await.unwrap_err();
        assert_eq!(error.to_string(), "TeamSpeak says: invalid loginname or password");
        assert!(run(&["serverlist\nserverstop"]).await.is_err());
    }
}
