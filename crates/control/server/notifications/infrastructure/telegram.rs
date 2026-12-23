//! Telegram's Bot API, with the bot each owner made for themselves.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use serde_json::{Value, json};

use super::{client, retry_after};
use crate::notifications::domain::{Failure, Message, Messenger, Refusal};

const API: &str = "https://api.telegram.org";
/// Telegram keeps updates for a day; the newest are enough to find a chat someone just wrote in.
const UPDATES: i32 = -100;
const MAX_TITLE: usize = 100;

/// The bot behind a token.
pub struct Bot {
    pub username: String,
    pub name: String,
}

/// A chat the bot heard from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chat {
    pub id: String,
    pub title: String,
    /// It sent the channel's own start code, so nobody but the owner is behind it.
    pub proven: bool,
}

/// Why the bot's chats could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchFailure {
    BadToken,
    /// Another program reads this bot's messages.
    Busy,
    Unreachable,
}

pub struct Telegram {
    http: Client,
    base: String,
}

impl Telegram {
    /// The official API, or a fake of it at `base` in tests.
    pub fn new(base: Option<&str>) -> Self {
        Self { http: client(), base: base.unwrap_or(API).trim_end_matches('/').to_owned() }
    }

    /// Whether `token` looks like one @BotFather gives; it becomes part of a URL.
    pub fn plausible(token: &str) -> bool {
        let Some((id, secret)) = token.split_once(':') else { return false };
        (5..=20).contains(&id.len())
            && id.bytes().all(|byte| byte.is_ascii_digit())
            && (20..=100).contains(&secret.len())
            && secret.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
    }

    /// The bot of `token`; `None` when Telegram does not know it.
    pub async fn bot(&self, token: &str) -> Result<Option<Bot>, Failure> {
        let me = match self.call(token, "getMe", json!({})).await {
            Ok(me) => me,
            Err(Failure::Refused(_)) => return Ok(None),
            Err(failure) => return Err(failure),
        };
        let text = |key: &str| me[key].as_str().unwrap_or_default().to_owned();
        Ok(Some(Bot { username: text("username"), name: text("first_name") }))
    }

    /// The chats that wrote to the bot or added it lately, each once.
    pub async fn chats(&self, token: &str, code: &str) -> Result<Vec<Chat>, SearchFailure> {
        let body = json!({ "offset": UPDATES, "timeout": 0, "allowed_updates": ["message", "my_chat_member"] });
        let updates = self.call(token, "getUpdates", body).await.map_err(|failure| match failure {
            Failure::Refused(_) => SearchFailure::BadToken,
            // A webhook is set, or another program is asking too.
            Failure::Rejected(409) => SearchFailure::Busy,
            _ => SearchFailure::Unreachable,
        })?;
        Ok(found(updates.as_array().map(Vec::as_slice).unwrap_or_default(), code))
    }

    /// The `result` of an API method. No error of the HTTP client leaves here: its text has the token in it.
    async fn call(&self, token: &str, method: &str, body: Value) -> Result<Value, Failure> {
        let request = self.http.post(format!("{}/bot{token}/{method}", self.base)).json(&body);
        let response = request.send().await.map_err(|_| Failure::Unreachable)?;
        let (status, wait) = (response.status().as_u16(), retry_after(response.headers()));
        // Something other than Telegram answered, such as a proxy: that says nothing about the bot.
        let mut answer: Value = response.json().await.map_err(|_| Failure::Unreachable)?;
        if answer["ok"] == true {
            return Ok(answer["result"].take());
        }
        if answer["ok"] != false {
            return Err(Failure::Unreachable);
        }
        Err(refusal(status, wait, &answer))
    }
}

#[async_trait]
impl Messenger for Telegram {
    async fn send(&self, token: &str, chat: &str, message: &Message) -> Result<(), Failure> {
        let body = json!({
            "chat_id": chat,
            // In code, Telegram makes neither mentions nor links of a name.
            "text": message.render(escape, |value| format!("<code>{}</code>", escape(value))),
            "parse_mode": "HTML",
            "link_preview_options": { "is_disabled": true },
        });
        self.call(token, "sendMessage", body).await.map(drop)
    }
}

/// What a refused call means for the channel. The words are those of Telegram's Bot API server.
fn refusal(status: u16, wait: Option<Duration>, answer: &Value) -> Failure {
    let parameters = &answer["parameters"];
    let why = answer["description"].as_str().unwrap_or_default().to_ascii_lowercase();
    match status {
        // 404 is what a token of the wrong form gets.
        401 | 404 => Failure::Refused(Refusal::BadToken),
        403 => Failure::Refused(Refusal::BotBlocked),
        429 => {
            let asked = parameters["retry_after"].as_u64().map(Duration::from_secs);
            Failure::Later(asked.or(wait).unwrap_or(Duration::from_secs(5)))
        }
        400 => match parameters["migrate_to_chat_id"].as_i64() {
            Some(chat) => Failure::Moved(chat.to_string()),
            None if why.contains("chat not found") => Failure::Refused(Refusal::ChatGone),
            None if why.contains("not enough rights") || why.contains("have no rights") => {
                Failure::Refused(Refusal::BotBlocked)
            }
            None => Failure::Rejected(status),
        },
        500.. => Failure::Unreachable,
        _ => Failure::Rejected(status),
    }
}

fn found(updates: &[Value], code: &str) -> Vec<Chat> {
    let mut chats: Vec<Chat> = Vec::new();
    for update in updates {
        let membership = &update["my_chat_member"];
        let event = if membership.is_object() { membership } else { &update["message"] };
        let chat = &event["chat"];
        let Some(id) = chat["id"].as_i64().map(|id| id.to_string()) else { continue };
        if matches!(membership["new_chat_member"]["status"].as_str(), Some("left" | "kicked")) {
            chats.retain(|known| known.id != id);
            continue;
        }
        let text = event["text"].as_str().unwrap_or_default();
        // `/start <code>` in a private chat, `/start@bot <code>` in a group.
        let mut words = text.split_whitespace();
        let proven = words.next().is_some_and(|word| word.starts_with("/start")) && words.next() == Some(code);
        match chats.iter_mut().find(|known| known.id == id) {
            Some(known) => known.proven |= proven,
            None => chats.push(Chat { id, title: title(chat), proven }),
        }
    }
    chats
}

/// A group's title, or a person's name with their username.
fn title(chat: &Value) -> String {
    let text = |key: &str| chat[key].as_str().filter(|text| !text.is_empty());
    let person = [text("first_name"), text("last_name")].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let name = text("title").map(str::to_owned).unwrap_or(person);
    let name = match text("username") {
        Some(username) => format!("{name} (@{username})"),
        None => name,
    };
    name.trim().chars().take(MAX_TITLE).collect()
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chat_is_proven_by_the_code_and_dropped_when_the_bot_was_removed() {
        let group = json!({ "id": -100, "type": "supergroup", "title": "Friends" });
        let gone = json!({ "id": -200, "type": "group", "title": "Old" });
        let member = |chat: &Value, status: &str| json!({ "my_chat_member": { "chat": chat, "new_chat_member": { "status": status } } });
        let updates = [
            json!({ "message": { "chat": { "id": 7, "first_name": "Eve", "username": "eve" }, "text": "/start wrong" } }),
            member(&gone, "member"),
            member(&group, "member"),
            json!({ "message": { "chat": group, "text": "/start@demand_bot c0de" } }),
            member(&gone, "kicked"),
        ];
        let chat = |id: &str, title: &str, proven| Chat { id: id.into(), title: title.into(), proven };
        assert_eq!(found(&updates, "c0de"), [chat("7", "Eve (@eve)", false), chat("-100", "Friends", true)]);
    }
}
