//! The state of a voice server as the tab shows it.

use voltrs::prelude::*;

use super::{Divider, Icon, Row};

/// ServerQuery's number for a person, as opposed to another query session.
const PERSON: u32 = 0;
/// The type of groups people can be in; the others are templates and query groups.
const REGULAR: u32 = 1;
const MUSIC: u32 = 5;

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceRoom {
    /// The virtual server's number, 1 for the only one.
    pub id: u32,
    pub name: String,
    pub welcome: String,
    /// Whether joining asks for a password.
    pub locked: bool,
    pub slots: u32,
    /// The picture TeamSpeak shows above the server's details; empty for none.
    pub banner: String,
    /// As in TeamSpeak's list: each channel is followed by those inside it.
    pub channels: Vec<VoiceChannel>,
    pub people: Vec<VoicePerson>,
    pub groups: Vec<VoiceGroup>,
    pub bans: Vec<VoiceBan>,
}

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceChannel {
    pub id: u32,
    /// The channel it is inside; 0 at the top.
    pub parent: u32,
    pub name: String,
    pub topic: String,
    /// How many fit in; `None` without a limit.
    pub limit: Option<u32>,
    pub locked: bool,
    /// Where people arrive.
    pub entry: bool,
    pub music: bool,
    /// Made by a person, and gone once it is empty.
    pub temporary: bool,
    /// The picture behind it in TeamSpeak 5 and newer; empty for none.
    pub picture: String,
    /// The ready icon it has.
    pub icon: Option<String>,
    /// It has an icon that is not in Demand's set.
    pub own_icon: bool,
    /// The heading of a divider, empty for a line; `None` for a channel people can enter.
    pub divider: Option<String>,
}

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoicePerson {
    /// The session's number, which someone else gets later.
    pub id: u32,
    /// The person's own number on this server.
    pub who: u32,
    pub name: String,
    pub channel: u32,
    /// Their microphone is off.
    pub muted: bool,
    /// Their sound is off, so they hear nobody.
    pub deaf: bool,
    pub away: bool,
    pub groups: Vec<u32>,
    /// Two letters; `None` when unknown.
    pub country: Option<String>,
}

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceGroup {
    pub id: u32,
    pub name: String,
}

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoiceBan {
    pub id: u32,
    /// The person's last name, or what the ban matches.
    pub name: String,
    pub reason: String,
    /// It matches an IP address. Everyone comes from one address through Demand's tunnel, so it can keep all out.
    pub by_address: bool,
    /// Seconds from its start; 0 for good.
    pub seconds: u32,
}

impl VoiceChannel {
    pub fn read(row: &Row) -> Option<Self> {
        let (name, parent) = (row.text("channel_name"), row.number("pid")?);
        let unlimited = row.flag("channel_flag_maxclients_unlimited");
        let icon = row.number("channel_icon_id").and_then(Icon::of);
        Some(Self {
            id: row.number("cid")?,
            parent,
            topic: row.text("channel_topic"),
            // -1 is no limit.
            limit: row.number("channel_maxclients").filter(|_| !unlimited),
            locked: row.flag("channel_flag_password"),
            entry: row.flag("channel_flag_default"),
            music: row.number("channel_codec") == Some(MUSIC),
            temporary: !row.flag("channel_flag_permanent") && !row.flag("channel_flag_semi_permanent"),
            picture: row.text("channel_banner_gfx_url"),
            icon: icon.map(|icon| icon.name.to_owned()),
            own_icon: icon.is_none() && !["", "0"].contains(&row.text("channel_icon_id").as_str()),
            // TeamSpeak draws dividers at the top level only.
            divider: Divider::read(&name).filter(|_| parent == 0),
            name,
        })
    }
}

impl VoicePerson {
    pub fn read(row: &Row) -> Option<Self> {
        if row.number("client_type")? != PERSON {
            return None;
        }
        Some(Self {
            id: row.number("clid")?,
            who: row.number("client_database_id")?,
            name: row.text("client_nickname"),
            channel: row.number("cid")?,
            muted: row.flag("client_input_muted") || !row.flag("client_input_hardware"),
            deaf: row.flag("client_output_muted") || !row.flag("client_output_hardware"),
            away: row.flag("client_away"),
            groups: row.text("client_servergroups").split(',').filter_map(|id| id.parse().ok()).collect(),
            country: Some(row.text("client_country")).filter(|code| code.len() == 2),
        })
    }
}

impl VoiceGroup {
    pub fn read(row: &Row) -> Option<Self> {
        (row.number("type")? == REGULAR).then_some(())?;
        Some(Self { id: row.number("sgid")?, name: row.text("name") })
    }
}

impl VoiceBan {
    pub fn read(row: &Row) -> Option<Self> {
        let names = ["lastnickname", "name", "ip", "uid"].map(|key| row.text(key));
        Some(Self {
            id: row.number("banid")?,
            name: names.into_iter().find(|name| !name.is_empty()).unwrap_or_default(),
            reason: row.text("reason"),
            by_address: !row.text("ip").is_empty(),
            seconds: row.number("duration").unwrap_or_default(),
        })
    }
}
