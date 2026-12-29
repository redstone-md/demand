//! Pictures and icons of channels. TeamSpeak 5 and newer show a channel's picture in the list; TeamSpeak 3 shows
//! its icon only.

use demand_protocol::v1::{WriteFile, file_request};
use voltrs::{Error, Result};

use super::Line;
use super::channels::find;
use crate::art::application::{ArtService, Pick};
use crate::art::domain::{ArtScope, ArtSlot, ArtSource};
use crate::voice::domain::{Command, Icon, VoiceRoom, design_url};

const ICON: &str = "i_icon_id";
/// Scales the picture to the row and keeps its proportions.
const KEEP_ASPECT: u32 = 2;

impl Line<'_> {
    /// Gives a channel a ready picture, an uploaded one or none. Uploads are kept by the panel, so a picture stays
    /// when the server moves to another machine.
    pub async fn set_picture(&self, id: u32, pick: Pick, art: &ArtService) -> Result<()> {
        let room = self.room().await?;
        let channel = find(&room, id)?;
        let subject = self.subject(id);
        let show = |url: &str| self.do_all(vec![pictured(Command::new("channeledit").with("cid", id), url)]);
        let _one_at_a_time = self.pictures.lock().await;
        let url = match pick {
            Pick::Upload(_) => {
                return match art.choose(ArtScope::Voice, &subject, ArtSlot::Banner, pick).await? {
                    Some(ArtSource::Image(image)) => {
                        show(&format!("{}/art/custom/{image}", self.origin.trim_end_matches('/'))).await
                    }
                    _ => Ok(()),
                };
            }
            Pick::Preset(design) => design_url(self.origin, &design, channel.divider.is_some())
                .ok_or_else(|| Error::validation([("preset", "Choose one of the listed designs")]))?,
            Pick::Default => String::new(),
        };
        show(&url).await?;
        // Only now: until then TeamSpeak shows the upload.
        art.forget(ArtScope::Voice, &subject).await
    }

    /// Gives a channel one of the ready icons, or none.
    pub async fn set_icon(&self, id: u32, icon: Option<&str>) -> Result<()> {
        let Some(name) = icon else {
            let command = Command::new("channeldelperm").with("cid", id).with("permsid", ICON);
            return self.do_all(vec![command]).await;
        };
        let icon = Icon::named(name).ok_or_else(|| Error::validation([("icon", "Choose one of the listed icons")]))?;
        self.set_icons(&self.room().await?, &[(id, icon)]).await
    }

    pub(super) async fn set_icons(&self, room: &VoiceRoom, icons: &[(u32, Icon)]) -> Result<()> {
        let mut commands = Vec::with_capacity(icons.len());
        for (id, icon) in icons {
            find(room, *id)?;
            // TeamSpeak finds its icons by the names of these files; its own upload does the same.
            let path = format!("files/virtualserver_{}/internal/icons/icon_{}", room.id, icon.id());
            let write =
                file_request::Op::Write(WriteFile { path, content: icon.content.to_vec(), ..WriteFile::default() });
            self.machines.file(self.machine_id, &self.server.id, write).await?;
            commands.push(
                Command::new("channeladdperm").with("cid", id).with("permsid", ICON).with("permvalue", icon.id()),
            );
        }
        if commands.is_empty() { Ok(()) } else { self.do_all(commands).await }
    }

    /// Drops the uploaded picture of a deleted channel.
    pub async fn forget_picture(&self, id: u32, art: &ArtService) -> Result<()> {
        art.forget(ArtScope::Voice, &self.subject(id)).await
    }

    fn subject(&self, channel: u32) -> String {
        format!("{}/{channel}", self.server.id)
    }
}

pub(super) fn pictured(command: Command, url: &str) -> Command {
    command.with("channel_banner_gfx_url", url).with("channel_banner_mode", KEEP_ASPECT)
}
