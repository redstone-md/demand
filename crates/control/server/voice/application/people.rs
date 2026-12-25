//! What can be done with the people on a voice server.

use voltrs::prelude::*;

use super::{Line, gone, within};
use crate::voice::domain::{Command, Row};

const MAX_REASON: usize = 80;
const MAX_MESSAGE: usize = 1000;
/// TeamSpeak's number for a kick off the server, not just out of the channel.
const FROM_SERVER: u32 = 5;
/// And for a message to one person.
const TO_PERSON: u32 = 1;
const MINUTE: u32 = 60;

pub enum PersonChange {
    Move {
        channel: u32,
    },
    Message {
        text: String,
    },
    Kick {
        reason: String,
    },
    /// For good with 0 minutes.
    Ban {
        reason: String,
        minutes: u32,
    },
    Group {
        group: u32,
        member: bool,
    },
}

impl Line<'_> {
    /// Changes the person with the session `id`, who the viewer saw as `name`: TeamSpeak gives a session's number
    /// to someone else once it is free.
    pub async fn change_person(&self, id: u32, name: &str, change: PersonChange) -> Result<()> {
        let people = self.run(vec![Command::new("clientlist").option("uid")]).await?.pop().unwrap_or_default();
        let same = |person: &&Row| person.number("clid") == Some(id) && person.text("client_nickname") == name;
        let person = people.iter().find(same).ok_or_else(gone)?;
        let kick = |reason: &str| {
            Command::new("clientkick").with("clid", id).with("reasonid", FROM_SERVER).with("reasonmsg", reason)
        };
        let commands = match change {
            PersonChange::Move { channel } if person.number("cid") == Some(channel) => return Ok(()),
            PersonChange::Move { channel } => vec![Command::new("clientmove").with("clid", id).with("cid", channel)],
            PersonChange::Message { text } => {
                let text = within("text", &text, MAX_MESSAGE)?;
                if text.is_empty() {
                    return Err(Error::validation([("text", "Type a message")]));
                }
                let send = Command::new("sendtextmessage").with("targetmode", TO_PERSON).with("target", id);
                vec![send.with("msg", text)]
            }
            PersonChange::Kick { reason } => vec![kick(&within("reason", &reason, MAX_REASON)?)],
            PersonChange::Ban { reason, minutes } => {
                let reason = within("reason", &reason, MAX_REASON)?;
                // Never by address, unlike TeamSpeak's own ban: through Demand's tunnel everyone has the same one.
                let ban = Command::new("banadd")
                    .with("uid", person.text("client_unique_identifier"))
                    .with("lastnickname", name)
                    .with("time", minutes.saturating_mul(MINUTE))
                    .with("banreason", &reason);
                vec![ban, kick(&reason)]
            }
            PersonChange::Group { group, member } => {
                let verb = if member { "servergroupaddclient" } else { "servergroupdelclient" };
                let database_id = person.number("client_database_id").ok_or_else(gone)?;
                vec![Command::new(verb).with("sgid", group).with("cldbid", database_id)]
            }
        };
        self.do_all(commands).await
    }

    pub async fn lift_ban(&self, id: u32) -> Result<()> {
        self.do_all(vec![Command::new("bandel").with("banid", id)]).await
    }
}
