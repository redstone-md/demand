//! Mojang's public API: accounts by name, profiles by id, and skin files.

use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use reqwest::StatusCode;
use serde::Deserialize;
use uuid::Uuid;
use voltrs::Result;

use crate::app::ResultExt;
use crate::heads::application::{Skin, Skins};

const NAMES: &str = "https://api.mojang.com/users/profiles/minecraft";
const PROFILES: &str = "https://sessionserver.mojang.com/session/minecraft/profile";
const TEXTURES: &str = "https://textures.minecraft.net/texture";
const TEXTURE_HOST: &str = "textures.minecraft.net";
/// The skin Steve has in the game itself since 1.19.3.
const STEVE: &str = "31f477eb1a7beee631c2ca64d06f8f68fa93a3386d04452ab27f43acdf1b60cb";
const TIMEOUT: Duration = Duration::from_secs(5);
/// A skin has 16 KB before compression, a profile less than 2 KB.
const MAX_BYTES: usize = 64 * 1024;

#[derive(Deserialize)]
struct Account {
    id: Uuid,
}

#[derive(Deserialize)]
struct Profile {
    #[serde(default)]
    properties: Vec<Property>,
}

#[derive(Deserialize)]
struct Property {
    name: String,
    value: String,
}

#[derive(Deserialize)]
struct Textures {
    textures: Kinds,
}

#[derive(Deserialize)]
struct Kinds {
    #[serde(rename = "SKIN")]
    skin: Option<Texture>,
}

#[derive(Deserialize)]
struct Texture {
    url: String,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    model: Option<String>,
}

pub struct Mojang {
    client: reqwest::Client,
}

impl Mojang {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .https_only(true)
            .build()
            .or_internal("cannot build the HTTP client")?;
        Ok(Self { client })
    }

    /// The body of an answer; `None` when Mojang has nothing at the address.
    async fn get(&self, address: &str) -> Result<Option<Bytes>, String> {
        let mut response = self.client.get(address).send().await.map_err(|error| error.without_url().to_string())?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND | StatusCode::NO_CONTENT => return Ok(None),
            status => return Err(format!("an answer of {status}")),
        }
        let mut body = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|error| error.without_url().to_string())? {
            if body.len() + chunk.len() > MAX_BYTES {
                return Err("an answer that is too large".into());
            }
            body.extend_from_slice(&chunk);
        }
        Ok(Some(body.into()))
    }
}

#[async_trait]
impl Skins for Mojang {
    async fn account(&self, name: &str) -> Result<Option<Uuid>, String> {
        let Some(body) = self.get(&format!("{NAMES}/{name}")).await? else { return Ok(None) };
        serde_json::from_slice::<Account>(&body).map(|account| Some(account.id)).map_err(|error| error.to_string())
    }

    async fn skin(&self, account: Uuid) -> Result<Option<Skin>, String> {
        let Some(body) = self.get(&format!("{PROFILES}/{}", account.simple())).await? else { return Ok(None) };
        let profile: Profile = serde_json::from_slice(&body).map_err(|error| error.to_string())?;
        let Some((id, slim)) = texture(&profile) else { return Ok(None) };
        Ok(self.get(&format!("{TEXTURES}/{id}")).await?.map(|png| Skin { png, slim }))
    }

    async fn steve(&self) -> Result<Bytes, String> {
        self.get(&format!("{TEXTURES}/{STEVE}")).await?.ok_or_else(|| "no file of Steve".into())
    }
}

/// The id of the skin file a profile names, and whether it has thin arms. Only the id is taken from the address, so nothing but Mojang's
/// texture host is ever asked.
fn texture(profile: &Profile) -> Option<(String, bool)> {
    let packed = &profile.properties.iter().find(|property| property.name == "textures")?.value;
    let textures: Textures = serde_json::from_slice(&STANDARD.decode(packed).ok()?).ok()?;
    let skin = textures.textures.skin?;
    let slim = skin.metadata.model.as_deref() == Some("slim");
    let address = url::Url::parse(&skin.url).ok()?;
    let id = address.path().strip_prefix("/texture/")?;
    let known = address.host_str() == Some(TEXTURE_HOST) && !id.is_empty() && id.len() <= 64;
    (known && id.bytes().all(|byte| byte.is_ascii_hexdigit())).then(|| (id.to_owned(), slim))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_of_the_texture_host_are_named() {
        let id = |address: &str| {
            let value = STANDARD.encode(format!(r#"{{"textures":{{"SKIN":{{"url":"{address}"}}}}}}"#));
            texture(&Profile { properties: vec![Property { name: "textures".into(), value }] }).map(|(id, _)| id)
        };
        assert_eq!(id("http://textures.minecraft.net/texture/29ab").as_deref(), Some("29ab"));
        for bad in [
            "http://textures.minecraft.net.evil.example/texture/29ab",
            "http://textures.minecraft.net@evil.example/texture/29ab",
            "http://textures.minecraft.net/texture/../29ab",
            "http://textures.minecraft.net/texture/",
            "file:///texture/29ab",
        ] {
            assert_eq!(id(bad), None, "{bad}");
        }
    }

    /// Asks the real Mojang: `cargo test -p demand-control -- --ignored mojang_has`.
    #[tokio::test]
    #[ignore = "asks Mojang"]
    async fn mojang_has_skins_and_steve() {
        let mojang = Mojang::new().unwrap();
        let account = mojang.account("jeb_").await.unwrap().unwrap();
        assert!(mojang.skin(account).await.unwrap().is_some());
        assert_eq!(mojang.steve().await.unwrap()[1..4], *b"PNG");
    }
}
