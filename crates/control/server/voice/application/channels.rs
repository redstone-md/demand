//! Channels and dividers: create, change, move and delete them, and add the ready set.

use std::collections::HashSet;

use voltrs::prelude::*;

use super::looks::pictured;
use super::{Line, gone, password, within};
use crate::voice::domain::{Command, Divider, Icon, Language, Place, VoiceChannel, VoiceRoom, design_url, layout};

/// TeamSpeak's own limit.
const MAX_NAME: usize = 40;
/// Room for a divider's prefix, such as `[cspacer12]`.
const MAX_HEADING: usize = 28;
const MAX_TOPIC: usize = 255;
const MAX_LIMIT: u32 = 1024;
const VOICE_CODEC: u32 = 4;
const MUSIC_CODEC: u32 = 5;
const BEST_QUALITY: u32 = 10;
/// More than anyone has unless a group gives it.
const NO_TALKING: u32 = 100;

/// What a person needs to open a room of their own inside a channel; TeamSpeak lets nobody by default.
const OWN_ROOMS: [(&str, u32); 9] = [
    ("b_channel_create_temporary", 1),
    ("b_channel_create_child", 1),
    ("b_channel_create_with_password", 1),
    ("b_channel_create_with_topic", 1),
    ("b_channel_create_modify_with_codec_opusvoice", 1),
    ("b_channel_create_modify_with_codec_opusmusic", 1),
    ("i_channel_create_modify_with_codec_maxquality", BEST_QUALITY),
    ("i_channel_min_depth", 1),
    ("i_channel_max_depth", 2),
];

/// A channel as its form sends it.
#[derive(Clone, Debug, Default)]
pub struct ChannelDraft {
    /// Empty for a divider that is a line.
    pub name: String,
    pub topic: String,
    pub limit: Option<u32>,
    /// `None` keeps what the channel has, an empty one takes it away.
    pub password: Option<String>,
    pub music: bool,
    pub divider: bool,
}

/// Where a channel goes among those beside it.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Step {
    Up,
    Down,
}

impl Line<'_> {
    /// Adds a channel at the end of those inside `parent`, 0 for the top.
    pub async fn add_channel(&self, parent: u32, draft: ChannelDraft) -> Result<()> {
        let room = self.room().await?;
        let parent = if draft.divider { 0 } else { parent };
        if parent != 0 && !room.channels.iter().any(|channel| channel.id == parent) {
            return Err(gone());
        }
        let last = beside(&room, parent).last().map_or(0, |channel| channel.id);
        let name = channel_name(&draft, &names(&room))?;
        let command = Command::new("channelcreate")
            .with("channel_name", name)
            .with("cpid", parent)
            .with("channel_order", last)
            .with("channel_flag_permanent", 1);
        let command = if draft.divider { closed(command) } else { sound(settings(command, &draft)?, draft.music) };
        self.do_all(vec![command]).await
    }

    pub async fn edit_channel(&self, id: u32, draft: ChannelDraft) -> Result<()> {
        let room = self.room().await?;
        let channel = find(&room, id)?;
        // A channel does not turn into a divider or back: people may be in it.
        let draft = ChannelDraft { divider: channel.divider.is_some(), ..draft };
        let mut others = names(&room);
        others.remove(&channel.name);
        let name = match &channel.divider {
            // Unchanged words keep an ornament of the owner's own.
            Some(shown) if shown == draft.name.trim() => channel.name.clone(),
            _ => channel_name(&draft, &others)?,
        };
        let mut command = Command::new("channeledit").with("cid", id);
        let renamed = name != channel.name;
        // TeamSpeak refuses a name the channel already has.
        if renamed {
            command = command.with("channel_name", name);
        }
        if draft.divider {
            return if renamed { self.do_all(vec![command]).await } else { Ok(()) };
        }
        command = settings(command, &draft)?;
        if draft.music != channel.music {
            command = sound(command, draft.music);
        }
        self.do_all(vec![command]).await
    }

    /// Changes places with the neighbour; one at the end stays.
    pub async fn move_channel(&self, id: u32, step: Step) -> Result<()> {
        let room = self.room().await?;
        let channel = find(&room, id)?;
        let row: Vec<_> = beside(&room, channel.parent).map(|channel| channel.id).collect();
        let Some(after) = place_after(&row, id, step) else { return Ok(()) };
        // `channelmove` is only for another parent.
        let command = Command::new("channeledit").with("cid", id).with("channel_order", after);
        self.do_all(vec![command]).await
    }

    /// Deletes a channel with those inside it and returns them all. The people in them arrive in the entry channel.
    pub async fn delete_channel(&self, id: u32) -> Result<Vec<u32>> {
        let room = self.room().await?;
        let mut deleted = vec![find(&room, id)?.id];
        // A parent comes before what is inside it.
        for channel in &room.channels {
            if deleted.contains(&channel.parent) {
                deleted.push(channel.id);
            }
        }
        self.do_all(vec![Command::new("channeldelete").with("cid", id).with("force", 1)]).await?;
        Ok(deleted)
    }

    /// Adds the ready set below what is there, without the channels the server already has.
    pub async fn add_layout(&self, language: Language) -> Result<()> {
        let room = self.room().await?;
        let mut commands = layout_commands(&room, layout(language), self.origin);
        if let Some(group) = self.newcomers().await? {
            commands.extend(OWN_ROOMS.map(|(permission, value)| {
                Command::new("servergroupaddperm")
                    .with("sgid", group)
                    .with("permsid", permission)
                    .with("permvalue", value)
                    .with("permnegated", 0)
                    .with("permskip", 0)
            }));
        }
        self.do_all(commands).await?;
        let room = self.room().await?;
        let bare = room
            .channels
            .iter()
            .filter(|channel| channel.icon.is_none() && !channel.own_icon && channel.divider.is_none());
        let icons = bare.filter_map(|channel| {
            let place = layout(language).iter().find(|place| place.name == channel.name)?;
            Some((channel.id, Icon::named(place.icon)?))
        });
        self.set_icons(&room, &icons.collect::<Vec<_>>()).await
    }

    /// The group people are in until someone gives them another.
    async fn newcomers(&self) -> Result<Option<u32>> {
        let info = self.run(vec![Command::new("serverinfo")]).await?;
        let row = info.first().and_then(|rows| rows.first());
        Ok(row.and_then(|row| row.number("virtualserver_default_server_group")))
    }
}

/// Commands for the places `room` does not have, each after the place before it, so the set stays in order when a
/// first try stopped halfway. TeamSpeak puts a new channel right after the one it is told, so the last one goes first.
fn layout_commands(room: &VoiceRoom, places: &[Place], origin: &str) -> Vec<Command> {
    let row: Vec<_> = beside(room, 0).collect();
    let at = |place: &Place| {
        row.iter().position(|channel| match &channel.divider {
            Some(heading) => place.divider && heading == place.name,
            None => !place.divider && channel.name == place.name,
        })
    };
    let first = places.iter().filter_map(at).min().unwrap_or(row.len());
    let mut after = first.checked_sub(1).map_or(0, |before| row[before].id);
    let mut taken = names(room);
    let create = |place: &Place| {
        if let Some(found) = at(place) {
            after = row[found].id;
            return None;
        }
        let name = if place.divider { Divider::of(place.name).name(&taken) } else { place.name.to_owned() };
        // Inside another channel.
        if taken.contains(&name) {
            return None;
        }
        taken.insert(name.clone());
        let mut command = Command::new("channelcreate")
            .with("channel_name", name)
            .with("channel_order", after)
            .with("channel_flag_permanent", 1);
        if let Some(url) = design_url(origin, place.design, place.divider) {
            command = pictured(command, &url);
        }
        if place.divider {
            return Some(closed(command));
        }
        command = limited(sound(command, place.music), place.limit);
        if place.quiet {
            command = command.with("channel_needed_talk_power", NO_TALKING);
        }
        Some(command.with("channel_topic", place.topic))
    };
    let mut commands: Vec<_> = places.iter().filter_map(create).collect();
    commands.reverse();
    commands
}

fn channel_name(draft: &ChannelDraft, taken: &HashSet<String>) -> Result<String> {
    if draft.divider {
        return Ok(Divider::of(&within("name", &draft.name, MAX_HEADING)?).name(taken));
    }
    let name = within("name", &draft.name, MAX_NAME)?;
    if name.is_empty() {
        return Err(Error::validation([("name", "Type a name")]));
    }
    if taken.contains(&name) {
        return Err(Error::validation([("name", "Another channel has this name")]));
    }
    Ok(name)
}

/// The settings of a channel people can enter.
fn settings(command: Command, draft: &ChannelDraft) -> Result<Command> {
    if draft.limit.is_some_and(|limit| !(1..=MAX_LIMIT).contains(&limit)) {
        return Err(Error::validation([("limit", "Between 1 and 1024 people")]));
    }
    let command = limited(command.with("channel_topic", within("topic", &draft.topic, MAX_TOPIC)?), draft.limit);
    Ok(match &draft.password {
        Some(typed) => command.with("channel_password", password(typed)?),
        None => command,
    })
}

fn limited(command: Command, limit: Option<u32>) -> Command {
    match limit {
        Some(limit) => command.with("channel_maxclients", limit).with("channel_flag_maxclients_unlimited", 0),
        None => command.with("channel_flag_maxclients_unlimited", 1),
    }
}

/// Nobody enters a divider.
fn closed(command: Command) -> Command {
    limited(command, Some(0))
}

fn sound(command: Command, music: bool) -> Command {
    let codec = if music { MUSIC_CODEC } else { VOICE_CODEC };
    command.with("channel_codec", codec).with("channel_codec_quality", BEST_QUALITY)
}

pub(super) fn find(room: &VoiceRoom, id: u32) -> Result<&VoiceChannel> {
    room.channels.iter().find(|channel| channel.id == id).ok_or_else(gone)
}

/// The channels inside `parent`, in their order.
fn beside(room: &VoiceRoom, parent: u32) -> impl Iterator<Item = &VoiceChannel> {
    room.channels.iter().filter(move |channel| channel.parent == parent)
}

fn names(room: &VoiceRoom) -> HashSet<String> {
    room.channels.iter().map(|channel| channel.name.clone()).collect()
}

/// The channel `id` has to come after to take one step in `row`, 0 for the first place; `None` at the end.
fn place_after(row: &[u32], id: u32, step: Step) -> Option<u32> {
    let at = row.iter().position(|other| *other == id)?;
    match step {
        Step::Up if at == 0 => None,
        Step::Up => Some(if at == 1 { 0 } else { row[at - 2] }),
        Step::Down => row.get(at + 1).copied(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_names_the_channel_to_come_after() {
        let row = [1, 2, 3];
        let steps = [(1, Step::Up), (2, Step::Up), (3, Step::Up), (1, Step::Down), (3, Step::Down)];
        assert_eq!(steps.map(|(id, step)| place_after(&row, id, step)), [None, Some(0), Some(1), Some(2), None]);
    }
}
