//! `demand setup …` and `demand health`, for the installer: they answer beside the running server, from its
//! database, so no secret has to be known in advance or travel over the network.

use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use voltrs::{Error, Result};

use crate::app::Services;
use crate::cache::Cache;
use crate::config::{Config, var};
use crate::db::Database;
use crate::mail::Mailer;

const USAGE: &str = "usage: demand setup link | demand setup machine <name> | demand health";

/// What the binary does instead of serving.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// Prints the link of the wizard; empty when the instance has an account.
    Link,
    /// Prints a one-time token that joins this machine.
    Machine(String),
    /// Succeeds while the web port answers.
    Health,
    Unknown,
}

impl Command {
    /// `None` when the arguments name no command, such as volt's `--emit-sdk`.
    pub fn parse(args: &[String]) -> Option<Self> {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["health"] => Some(Self::Health),
            ["setup", "link"] => Some(Self::Link),
            ["setup", "machine", name] => Some(Self::Machine((*name).to_owned())),
            ["setup" | "health", ..] => Some(Self::Unknown),
            _ => None,
        }
    }

    /// Prints the answer alone on standard output; the exit code tells whether it worked.
    pub fn run(self) -> i32 {
        let answer = match self {
            Self::Unknown => Err(Error::bad_request(USAGE)),
            Self::Health => health(),
            command => match tokio::runtime::Builder::new_current_thread().enable_all().build() {
                Ok(runtime) => runtime.block_on(command.ask()),
                Err(error) => Err(Error::internal(error.to_string())),
            },
        };
        match answer {
            Ok(text) => {
                println!("{text}");
                0
            }
            Err(error) => {
                eprintln!("{}", error.message());
                1
            }
        }
    }

    async fn ask(self) -> Result<String> {
        let config = Config::from_env()?;
        let db = Database::connect(&config.database_url).await?;
        let mailer = Mailer::new(&config)?;
        let services = Services { config, db, cache: Cache::connect(None).await?, mailer };
        let setup = super::service(&services);
        match self {
            Self::Machine(name) => {
                let owner = setup.machine_owner().await?;
                let issued = crate::machines::service(&services).issue(&owner, &name).await?;
                Ok(issued.join.split_whitespace().last().unwrap_or_default().to_owned())
            }
            _ => Ok(setup.link().await?.unwrap_or_default()),
        }
    }
}

fn health() -> Result<String> {
    let port = var("PORT").and_then(|port| port.parse().ok()).unwrap_or(3000);
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&address, Duration::from_secs(3))
        .map(|_| "ok".to_owned())
        .map_err(|error| Error::internal(format!("port {port}: {error}")))
}

#[cfg(test)]
mod tests {
    use super::Command;

    #[test]
    fn only_the_installers_words_keep_the_server_from_starting() {
        let parse = |line: &str| Command::parse(&line.split(' ').map(str::to_owned).collect::<Vec<_>>());
        assert_eq!(parse("setup machine my-box"), Some(Command::Machine("my-box".into())));
        assert_eq!(parse("setup"), Some(Command::Unknown));
        assert_eq!(parse("--emit-sdk .volt/types"), None);
    }
}
