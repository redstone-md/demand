//! From an event to the owner's channels: who wants it, whether it was sent lately, and sending it with retries.

use std::sync::{Arc, PoisonError};
use std::time::Duration;

use voltrs::{Result, log};

use super::{NotificationService, Subject};
use crate::app::now;
use crate::notifications::domain::{About, Channel, ChannelKind, Event, Failure, Message, Messenger};

/// A service that asks for a longer pause than this does not get the message.
const MAX_WAIT: Duration = Duration::from_secs(60 * 60);
/// Messages waiting for one channel; more are dropped, since nobody reads that many.
const MAX_WAITING: usize = 20;
/// Longer than any event is kept quiet.
const KEEP_MARKS: i64 = 100 * 24 * 3600;

/// What became of an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Sent,
    /// It was sent lately; it may be sent again after this time.
    Quiet(Duration),
    /// Nobody wants to know, or what it is about is gone.
    Nobody,
}

impl NotificationService {
    /// Hands the event to the owner's channels. They send on their own; this waits for none of them.
    pub async fn deliver(&self, event: &Event) -> Result<Outcome> {
        let world = self.world()?;
        let subject = match &event.about {
            About::Server(id) => world.server(id).await?,
            About::Machine(id) => world.machine(id).await?,
            About::Cloud { owner_id, name, .. } => Some(Subject { owner_id: owner_id.clone(), name: name.clone() }),
        };
        let Some(subject) = subject else { return Ok(Outcome::Nobody) };
        let rule = event.what.rule();
        let mut channels = self.channels.list(&subject.owner_id).await?;
        channels.retain(|channel| channel.active() && channel.wants(rule.kind));
        // Not recorded as sent, so a channel added later still hears of what lasts, such as a full disk.
        if channels.is_empty() {
            return Ok(Outcome::Nobody);
        }
        if let Some(wait) = self.admit(&event.key(), rule.quiet).await? {
            return Ok(Outcome::Quiet(wait));
        }
        for channel in channels {
            let language = channel.preferences.language;
            let link = format!("{}{}", self.app_url, language.page(&event.page()));
            self.enqueue(channel.id, Message::new(&event.what, &subject.name, language, link));
        }
        Ok(Outcome::Sent)
    }

    /// Records the event as sent now, or tells how long it still has to stay quiet.
    async fn admit(&self, key: &str, quiet: Duration) -> Result<Option<Duration>> {
        if quiet.is_zero() {
            return Ok(None);
        }
        let _turn = self.admitting.lock().await;
        let at = now();
        if let Some(last) = self.marks.last(key).await? {
            let left = last + quiet.as_secs() as i64 - at;
            if left > 0 {
                return Ok(Some(Duration::from_secs(left as u64)));
            }
        }
        self.marks.mark(key, at).await?;
        self.marks.prune(at - KEEP_MARKS).await?;
        Ok(None)
    }

    fn enqueue(&self, channel_id: String, message: Message) {
        let Some(me) = self.me.upgrade() else { return };
        let lane =
            self.lanes.lock().unwrap_or_else(PoisonError::into_inner).entry(channel_id.clone()).or_default().clone();
        // The map holds one, and every message that waits or is being sent another.
        if Arc::strong_count(&lane) > MAX_WAITING + 1 {
            log::warn(&format!("notification channel {channel_id}: too many messages wait, one was dropped"));
            return;
        }
        tokio::spawn(async move {
            let _turn = lane.lock().await;
            if let Err(error) = me.carry(&channel_id, &message).await {
                log::error(&format!("notification channel {channel_id}: {}", error.message()));
            }
        });
    }

    /// Sends one message, trying again while that may help.
    async fn carry(&self, channel_id: &str, message: &Message) -> Result<()> {
        let mut pauses = self.timing.retries.iter();
        loop {
            // Read again each time: its owner may have deleted it or switched it off meanwhile.
            let channel = self.channels.get(channel_id).await?.filter(Channel::active);
            let Some(channel) = channel else { return Ok(()) };
            let Err(failure) = self.send(&channel, message).await? else { return Ok(()) };
            let pause = pauses.next().copied();
            let pause = match (&failure, pause) {
                (Failure::Refused(_), _) => return Ok(()),
                (Failure::Moved(_), Some(_)) => Duration::ZERO,
                (Failure::Later(asked), Some(_)) if *asked <= MAX_WAIT => *asked,
                (Failure::Unreachable, Some(pause)) => pause,
                _ => {
                    log::warn(&format!("notification channel {channel_id}: a message was not sent: {failure:?}"));
                    return Ok(());
                }
            };
            tokio::time::sleep(pause).await;
        }
    }

    /// Sends the message once and keeps what the service says about the channel itself.
    pub(super) async fn send(&self, channel: &Channel, message: &Message) -> Result<std::result::Result<(), Failure>> {
        let secret = self.sealer()?.open(&channel.sealed_secret)?;
        let messenger: &dyn Messenger = match channel.kind {
            ChannelKind::Telegram => &self.telegram,
            ChannelKind::Discord => &self.discord,
        };
        let sent = messenger.send(&secret, &channel.chat, message).await;
        match &sent {
            Err(Failure::Refused(refusal)) => {
                log::warn(&format!("notification channel {} is refused: {refusal:?}", channel.id));
                self.channels.set_refused(&channel.id, Some(*refusal)).await?;
            }
            Err(Failure::Moved(chat)) => self.channels.set_chat(&channel.id, chat, &channel.place).await?,
            // It works again, as after the bot was unblocked.
            Ok(()) if channel.refused.is_some() => self.channels.set_refused(&channel.id, None).await?,
            _ => {}
        }
        Ok(sent)
    }

    pub(super) fn drop_lane(&self, channel_id: &str) {
        self.lanes.lock().unwrap_or_else(PoisonError::into_inner).remove(channel_id);
    }
}
