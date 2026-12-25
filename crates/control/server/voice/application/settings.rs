//! The voice server itself: its name, welcome, password and banner, and keys that give rights on it.

use voltrs::{Error, Result};

use super::{Line, within};
use crate::voice::domain::Command;

const MAX_NAME: usize = 64;
const MAX_WELCOME: usize = 1024;
const MAX_PASSWORD: usize = 64;
const MAX_BANNER: usize = 2000;
/// Scales the banner to the window and keeps its proportions.
const KEEP_ASPECT: u32 = 2;
/// The kind of key that puts whoever uses it into a server group.
const GROUP_KEY: u32 = 0;

pub struct SettingsDraft {
    pub name: String,
    pub welcome: String,
    /// `None` keeps the one there is, an empty one takes it away.
    pub password: Option<String>,
    /// The address of a picture; empty for none.
    pub banner: String,
}

impl Line<'_> {
    pub async fn save_settings(&self, draft: SettingsDraft) -> Result<()> {
        let name = within("name", &draft.name, MAX_NAME)?;
        if name.is_empty() {
            return Err(Error::validation([("name", "Type a name")]));
        }
        let banner = within("banner", &draft.banner, MAX_BANNER)?;
        if !banner.is_empty() && !["https://", "http://"].iter().any(|scheme| banner.starts_with(scheme)) {
            return Err(Error::validation([("banner", "Use the address of a picture, with https://")]));
        }
        let mut command = Command::new("serveredit")
            .with("virtualserver_name", name)
            .with("virtualserver_welcomemessage", within("welcome", &draft.welcome, MAX_WELCOME)?)
            .with("virtualserver_hostbanner_gfx_url", banner)
            .with("virtualserver_hostbanner_mode", KEEP_ASPECT);
        if let Some(password) = &draft.password {
            command = command.with("virtualserver_password", within("password", password, MAX_PASSWORD)?);
        }
        self.do_all(vec![command]).await
    }

    /// A key that puts the first person to use it into `group`.
    pub async fn create_key(&self, group: u32) -> Result<String> {
        let command = Command::new("privilegekeyadd")
            .with("tokentype", GROUP_KEY)
            .with("tokenid1", group)
            .with("tokenid2", 0)
            .with("tokendescription", "Demand");
        let answer = self.run(vec![command]).await?;
        let key = answer.first().and_then(|rows| rows.first()).map(|row| row.text("token")).unwrap_or_default();
        if key.is_empty() { Err(Error::bad_request("TeamSpeak made no key. Try again.")) } else { Ok(key) }
    }
}
