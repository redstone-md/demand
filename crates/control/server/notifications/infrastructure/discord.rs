//! Discord webhooks.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use serde_json::{Value, json};
use url::Url;

use super::{client, retry_after};
use crate::notifications::domain::{Failure, Message, Messenger, Refusal};

const API: &str = "https://discord.com";
const HOSTS: [&str; 6] = [
    "discord.com",
    "ptb.discord.com",
    "canary.discord.com",
    "discordapp.com",
    "ptb.discordapp.com",
    "canary.discordapp.com",
];
/// `SUPPRESS_EMBEDS`: no preview of the panel's sign-in page.
const NO_PREVIEW: u32 = 1 << 2;
/// Discord's code for a webhook that does not exist.
const UNKNOWN_WEBHOOK: u64 = 10015;

pub struct Discord {
    http: Client,
    base: String,
}

impl Discord {
    /// Discord itself, or a fake of it at `base` in tests.
    pub fn new(base: Option<&str>) -> Self {
        Self { http: client(), base: base.unwrap_or(API).trim_end_matches('/').to_owned() }
    }

    /// The `id/token` of a webhook URL, or `None` for any other. Only these two are kept and the rest of the
    /// address is Demand's own, so what someone pastes never decides which host the panel calls.
    pub fn webhook(url: &str) -> Option<String> {
        let url = Url::parse(url.trim()).ok()?;
        let plain = url.scheme() == "https" && url.port().is_none() && url.username().is_empty();
        if !plain || url.password().is_some() || !HOSTS.contains(&url.host_str()?) {
            return None;
        }
        let mut parts: Vec<&str> = url.path_segments()?.collect();
        // `/api/v10/webhooks/...` is the same webhook.
        if parts.get(1).is_some_and(|part| {
            part.strip_prefix('v').is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        }) {
            parts.remove(1);
        }
        let ["api", "webhooks", id, token] = parts[..] else { return None };
        let digits = (15..=25).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit());
        let word = (20..=120).contains(&token.len())
            && token.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
        (digits && word).then(|| format!("{id}/{token}"))
    }

    /// The name the webhook writes under.
    pub async fn name(&self, webhook: &str) -> Result<String, Failure> {
        let found = self.answer(self.http.get(self.url(webhook))).await?;
        Ok(found["name"].as_str().unwrap_or_default().chars().take(100).collect())
    }

    fn url(&self, webhook: &str) -> String {
        format!("{}/api/webhooks/{webhook}", self.base)
    }

    /// No error of the HTTP client leaves here: its text has the webhook in it.
    async fn answer(&self, request: reqwest::RequestBuilder) -> Result<Value, Failure> {
        let response = request.send().await.map_err(|_| Failure::Unreachable)?;
        let (status, wait) = (response.status(), retry_after(response.headers()));
        let answer: Value = response.json().await.unwrap_or_default();
        if status.is_success() {
            return Ok(answer);
        }
        Err(match status.as_u16() {
            // Discord says in the body who refused; a 404 of something in between says nothing about the webhook.
            401 | 403 | 404 if answer["code"].as_u64() == Some(UNKNOWN_WEBHOOK) || status == 401 => {
                Failure::Refused(Refusal::WebhookGone)
            }
            404 | 500.. => Failure::Unreachable,
            429 => {
                let asked = answer["retry_after"].as_f64().and_then(|wait| Duration::try_from_secs_f64(wait).ok());
                Failure::Later(asked.or(wait).unwrap_or(Duration::from_secs(5)))
            }
            other => Failure::Rejected(other),
        })
    }
}

#[async_trait]
impl Messenger for Discord {
    async fn send(&self, webhook: &str, _chat: &str, message: &Message) -> Result<(), Failure> {
        let body = json!({
            "content": message.render(str::to_owned, |value| format!("**{}**", escape(value))),
            "allowed_mentions": { "parse": [] },
            "flags": NO_PREVIEW,
        });
        self.answer(self.http.post(self.url(webhook)).query(&[("wait", "true")]).json(&body)).await.map(drop)
    }
}

/// Discord takes a backslash before any punctuation as that character, without its meaning.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii_punctuation() {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_webhook_of_discord_is_taken() {
        let (id, token) = ("123456789012345678", "abcdefghijklmnopqrstuvwxyz_-0123");
        let kept = Some(format!("{id}/{token}"));
        for host in HOSTS {
            assert_eq!(Discord::webhook(&format!(" https://{host}/api/webhooks/{id}/{token} ")), kept);
        }
        assert_eq!(Discord::webhook(&format!("https://discord.com/api/v10/webhooks/{id}/{token}?wait=true")), kept);
        for hostile in [
            format!("http://discord.com/api/webhooks/{id}/{token}"),
            format!("https://discord.com.evil.example/api/webhooks/{id}/{token}"),
            format!("https://discord.com@127.0.0.1/api/webhooks/{id}/{token}"),
            format!("https://discord.com:8443/api/webhooks/{id}/{token}"),
            format!("https://169.254.169.254/api/webhooks/{id}/{token}"),
            format!("https://discord.com/api/webhooks/{id}/{token}/slack"),
            format!("https://discord.com/api/users/{id}/{token}"),
            format!("https://discord.com/api/webhooks/{id}/..%2F..%2Fusers%2F@me%2Fxxxx"),
        ] {
            assert_eq!(Discord::webhook(&hostile), None, "{hostile}");
        }
    }
}
