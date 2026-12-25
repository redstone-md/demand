//! Use cases of a voice server: read it whole, and change its channels, its people and itself.

mod channels;
mod looks;
mod people;
mod settings;

use demand_eggs::Egg;
use demand_protocol::v1::{AskTeamspeak, Feature, PlayerQuery, file_reply, file_request};
use voltrs::{Error, Result};

pub use channels::{ChannelDraft, Step};
pub use people::PersonChange;
pub use settings::SettingsDraft;

use super::domain::{Command, Row, VoiceBan, VoiceChannel, VoiceGroup, VoicePerson, VoiceRoom, rows};
use crate::machines::application::{MachineService, OFFLINE};
use crate::machines::domain::RunPhase;
use crate::servers::application::{PlayerSource, player_source, probe};
use crate::servers::domain::Server;

const NOT_ONLINE: &str = "Start the server first: its channels can be reached only while it runs.";
const OUTDATED: &str = "The agent on this machine is too old to manage TeamSpeak; update it.";
const NO_QUERY: &str =
    "Demand cannot sign in to this TeamSpeak server. Check its query port and password in the game settings.";
const GONE: &str = "This no longer exists on the voice server. The page shows what is there now.";

const MAX_PASSWORD: usize = 64;

/// Whether the egg's server is one this module can manage.
pub fn is_voice(egg: &Egg) -> bool {
    player_source(egg) == Some(PlayerSource::Teamspeak)
}

/// Asks voice servers through the agents of their machines.
pub struct VoiceService {
    /// The panel's address, which channels show pictures from.
    origin: String,
    /// One picture changes at a time, so the stored one and the one TeamSpeak shows stay the same.
    pictures: tokio::sync::Mutex<()>,
}

/// A voice server that runs, and the way to it.
pub struct Line<'a> {
    machines: &'a MachineService,
    server: &'a Server,
    machine_id: &'a str,
    origin: &'a str,
    pictures: &'a tokio::sync::Mutex<()>,
    query_port: u32,
    secret: &'static str,
}

impl VoiceService {
    pub fn new(origin: &str) -> Self {
        Self { origin: origin.to_owned(), pictures: tokio::sync::Mutex::default() }
    }

    /// The way to `server`, if it is online and answers ServerQuery.
    pub fn open<'a>(&'a self, server: &'a Server, egg: &Egg, machines: &'a MachineService) -> Result<Line<'a>> {
        let machine_id = server.machine_id.as_deref().ok_or_else(|| Error::bad_request(NOT_ONLINE))?;
        let run = machines.live().server_run(machine_id, &server.id).ok_or_else(|| Error::bad_request(OFFLINE))?;
        if run.is_none_or(|run| run.phase != RunPhase::Online) {
            return Err(Error::bad_request(NOT_ONLINE));
        }
        if machines.lacks(machine_id, Feature::Teamspeak) {
            return Err(Error::bad_request(OUTDATED));
        }
        let probe = probe(egg, server);
        let port = probe.ports.first().copied().filter(|_| probe.query == PlayerQuery::Teamspeak);
        let query_port = port.ok_or_else(|| Error::bad_request(NO_QUERY))?;
        Ok(Line {
            origin: &self.origin,
            pictures: &self.pictures,
            machines,
            server,
            machine_id,
            query_port,
            secret: probe.secret,
        })
    }
}

impl Line<'_> {
    /// Runs `commands` in one session and returns the rows each printed.
    async fn run(&self, commands: Vec<Command>) -> Result<Vec<Vec<Row>>> {
        let ask = AskTeamspeak {
            port: self.query_port,
            secret: self.secret.to_owned(),
            voice_port: self.server.port.into(),
            commands: commands.into_iter().map(Command::into_line).collect(),
        };
        let op = file_request::Op::Teamspeak(ask);
        match self.machines.file(self.machine_id, &self.server.id, op).await? {
            file_reply::Result::Teamspeak(reply) => Ok(reply.answers.iter().map(|answer| rows(answer)).collect()),
            _ => Err(Error::bad_request(OUTDATED)),
        }
    }

    pub async fn room(&self) -> Result<VoiceRoom> {
        let list = |name: &str, options: &[&str]| {
            options.iter().fold(Command::new(name), |command, option| command.option(option))
        };
        let answers = self
            .run(vec![
                list("serverinfo", &[]),
                list("channellist", &["topic", "flags", "voice", "limits", "icon", "banners"]),
                list("clientlist", &["voice", "away", "groups", "country"]),
                list("servergrouplist", &[]),
                list("banlist", &[]),
            ])
            .await?;
        let [info, channels, people, groups, bans] = answers.try_into().map_err(|_| Error::bad_request(NO_QUERY))?;
        let info = info.into_iter().next().unwrap_or_default();
        let mut people: Vec<_> = people.iter().filter_map(VoicePerson::read).collect();
        people.sort_by_cached_key(|person| person.name.to_lowercase());
        Ok(VoiceRoom {
            id: info.number("virtualserver_id").unwrap_or(1),
            name: info.text("virtualserver_name"),
            welcome: info.text("virtualserver_welcomemessage"),
            locked: info.flag("virtualserver_flag_password"),
            slots: info.number("virtualserver_maxclients").unwrap_or_default(),
            banner: info.text("virtualserver_hostbanner_gfx_url"),
            channels: channels.iter().filter_map(VoiceChannel::read).collect(),
            people,
            groups: groups.iter().filter_map(VoiceGroup::read).collect(),
            bans: bans.iter().filter_map(VoiceBan::read).collect(),
        })
    }

    async fn do_all(&self, commands: Vec<Command>) -> Result<()> {
        self.run(commands).await.map(drop)
    }
}

fn gone() -> Error {
    Error::bad_request(GONE)
}

/// `text` trimmed, if it has at most `max` characters.
fn within(field: &'static str, text: &str, max: usize) -> Result<String> {
    short(field, text.trim(), max)
}

/// A password as it was typed: spaces count.
fn password(text: &str) -> Result<String> {
    short("password", text, MAX_PASSWORD)
}

fn short(field: &'static str, text: &str, max: usize) -> Result<String> {
    if text.chars().count() > max {
        return Err(Error::validation([(field, format!("Use at most {max} characters"))]));
    }
    Ok(text.to_owned())
}
