//! How the launcher looks at this address: its name and colours, links and news.

use serde::Serialize;
use url::Url;
use voltrs::prelude::*;

pub const MAX_LINKS: usize = 8;
pub const MAX_NEWS: usize = 30;
const MAX_NAME: usize = 40;
const MAX_LABEL: usize = 30;
const MAX_URL: usize = 500;
const MAX_TITLE: usize = 100;
const MAX_BODY: usize = 5000;

/// The launcher's colours, `#rrggbb`.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Palette {
    pub background: String,
    pub surface: String,
    pub border: String,
    pub accent: String,
    pub text: String,
    pub muted: String,
}

impl Default for Palette {
    fn default() -> Self {
        let [background, surface, border, accent, text, muted] =
            ["#0c0e0d", "#171a18", "#2a2f2c", "#34d47f", "#f4f7f5", "#98a39d"].map(str::to_owned);
        Self { background, surface, border, accent, text, muted }
    }
}

/// A button on the launcher's first page.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LauncherLink {
    pub label: String,
    pub url: String,
}

#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub name: String,
    pub palette: Palette,
    pub links: Vec<LauncherLink>,
    /// A path at the panel's address, as is the next one. Stands beside the name.
    pub logo_url: Option<String>,
    /// Behind the sign-in and the servers without a banner.
    pub background_url: Option<String>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            name: "Demand".into(),
            palette: Palette::default(),
            links: Vec::new(),
            logo_url: None,
            background_url: None,
        }
    }
}

/// A picture of the place itself.
#[model]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LookPicture {
    Logo,
    Background,
}

/// A post in the launcher.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Post {
    pub id: i64,
    pub title: String,
    /// Markdown.
    pub body: String,
    /// Unix seconds.
    pub published_at: i64,
    /// A path at the panel's address.
    pub image_url: Option<String>,
}

impl Look {
    /// The look as it is stored, or what is wrong with it.
    pub fn checked(self) -> Result<Self> {
        let name = short("name", &self.name, MAX_NAME)?;
        let Palette { background, surface, border, accent, text, muted } = &self.palette;
        if ![background, surface, border, accent, text, muted].into_iter().all(|color| is_color(color)) {
            return Err(Error::validation([("palette", "Write colours like #34d47f.")]));
        }
        if self.links.len() > MAX_LINKS {
            return Err(Error::validation([("links", format!("Up to {MAX_LINKS} links fit."))]));
        }
        let links = self.links.iter().cloned().map(LauncherLink::checked).collect::<Result<_>>()?;
        Ok(Self { name, links, ..self })
    }
}

impl LauncherLink {
    fn checked(self) -> Result<Self> {
        let label = short("links", &self.label, MAX_LABEL)?;
        let refused = || Error::validation([("links", "Enter full addresses, such as https://discord.gg/abc.")]);
        let url = Url::parse(self.url.trim()).ok().filter(|url| matches!(url.scheme(), "https" | "http"));
        let url = url.filter(|url| url.has_host() && url.as_str().len() <= MAX_URL).ok_or_else(refused)?;
        Ok(Self { label, url: url.into() })
    }

    /// The launcher's own name of a picture for the link.
    pub fn icon(&self) -> &'static str {
        let host = Url::parse(&self.url).ok().and_then(|url| url.host_str().map(str::to_owned)).unwrap_or_default();
        let on = |sites: &[&str]| sites.iter().any(|site| host == *site || host.ends_with(&format!(".{site}")));
        if on(&["discord.gg", "discord.com", "t.me", "telegram.me"]) {
            "chat"
        } else if on(&["youtube.com", "youtu.be", "twitch.tv"]) {
            "video"
        } else if on(&["vk.com"]) {
            "users"
        } else if on(&["boosty.to", "patreon.com", "donationalerts.com", "ko-fi.com"]) {
            "heart"
        } else {
            "globe"
        }
    }
}

impl Post {
    pub fn checked(self) -> Result<Self> {
        let title = short("title", &self.title, MAX_TITLE)?;
        let body = self.body.trim().to_owned();
        if body.chars().count() > MAX_BODY {
            return Err(Error::validation([("body", format!("Use up to {MAX_BODY} characters."))]));
        }
        Ok(Self { title, body, ..self })
    }
}

fn short(field: &'static str, text: &str, most: usize) -> Result<String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > most || text.chars().any(char::is_control) {
        return Err(Error::validation([(field, format!("Enter 1 to {most} characters."))]));
    }
    Ok(text.to_owned())
}

fn is_color(text: &str) -> bool {
    text.strip_prefix('#').is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// The colours under the names the launcher gives them.
#[derive(Serialize)]
pub struct WirePalette {
    pub background: String,
    pub surface: String,
    pub border: String,
    pub accent: String,
    pub text_primary: String,
    pub text_secondary: String,
}

impl From<Palette> for WirePalette {
    fn from(palette: Palette) -> Self {
        let Palette { background, surface, border, accent, text, muted } = palette;
        Self { background, surface, border, accent, text_primary: text, text_secondary: muted }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_lead_only_to_sites() {
        let link = |url: &str| LauncherLink { label: "Chat".into(), url: url.into() }.checked();
        assert_eq!(link(" https://discord.gg/abc ").unwrap().icon(), "chat");
        assert_eq!(link("https://notdiscord.gg/abc").unwrap().icon(), "globe");
        for url in ["javascript:alert(1)", "file:///etc/passwd", "discord.gg/abc", ""] {
            assert!(link(url).is_err(), "{url}");
        }
        let odd = Look { palette: Palette { accent: "red".into(), ..Palette::default() }, ..Look::default() };
        assert!(odd.checked().is_err());
    }
}
