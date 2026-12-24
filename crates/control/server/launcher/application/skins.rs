//! What players wear, and the profile a game reads it from.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;
use voltrs::{Error, Result, log};

use super::{LauncherService, Signer};
use crate::app::now;
use crate::launcher::domain::{Player, SkinPart, Texture};

const KEY: &str = "launcher_key";

impl LauncherService {
    /// What each of the players wears.
    pub async fn worn(&self, player_ids: &[String]) -> Result<Vec<Texture>> {
        self.textures.of(player_ids).await
    }

    pub async fn wear(&self, player_id: &str, part: SkinPart, file: &[u8], slim: bool) -> Result<()> {
        let png = part.picture(file)?;
        let sha256 = hex::encode(Sha256::digest(&png));
        let slim = slim && part == SkinPart::Skin;
        self.textures.put(&Texture { player_id: player_id.to_owned(), part, sha256, slim }, &png).await
    }

    /// The owner dresses a player.
    pub async fn dress(&self, id: &str, part: SkinPart, file: &[u8], slim: bool) -> Result<Player> {
        let player = self.mine(id).await?;
        self.wear(&player.id, part, file, slim).await?;
        Ok(player)
    }

    pub async fn undress(&self, id: &str, part: SkinPart) -> Result<Player> {
        let player = self.mine(id).await?;
        self.textures.take_off(&player.id, part).await?;
        Ok(player)
    }

    pub async fn take_off(&self, player_id: &str, part: SkinPart) -> Result<()> {
        self.textures.take_off(player_id, part).await
    }

    pub async fn texture(&self, sha256: &str) -> Result<Option<Bytes>> {
        self.textures.picture(sha256).await
    }

    /// The launcher player a server means by this name and id. Somebody with a Mojang account may bear the same
    /// name on a server outside the launcher.
    pub async fn known(&self, name: &str, id: Option<Uuid>) -> Result<Option<Player>> {
        let player = self.players.by_name(&self.owner().await?, name).await?;
        Ok(player.filter(|player| id.is_none_or(|id| player.profile_id == id.simple().to_string())))
    }

    pub async fn skin_of(&self, player: &Player) -> Result<Option<Bytes>> {
        let worn = self.worn(std::slice::from_ref(&player.id)).await?;
        match worn.iter().find(|texture| texture.part == SkinPart::Skin) {
            Some(skin) => self.texture(&skin.sha256).await,
            None => Ok(None),
        }
    }

    /// The player as games see them, skin and cape included and signed.
    pub async fn profile(&self, player: &Player) -> Result<Value> {
        let mut worn = self.worn(std::slice::from_ref(&player.id)).await?;
        let signer = if worn.is_empty() { None } else { self.signer().await };
        if signer.is_none() {
            worn.clear();
        }
        let mut properties = Vec::new();
        if let Some(signer) = signer {
            let mut textures = Map::new();
            for texture in worn {
                let mut shown = json!({ "url": format!("{}/textures/{}", self.login_url(), texture.sha256) });
                if texture.slim {
                    shown["metadata"] = json!({ "model": "slim" });
                }
                textures.insert(texture.part.as_str().to_ascii_uppercase(), shown);
            }
            let payload = json!({
                "timestamp": now() * 1000,
                "profileId": player.profile_id,
                "profileName": player.name,
                "textures": textures,
            });
            let value = STANDARD.encode(payload.to_string());
            let signature = signer.sign(&value)?;
            properties.push(json!({ "name": "textures", "value": value, "signature": signature }));
        }
        Ok(json!({ "id": player.profile_id, "name": player.name, "properties": properties }))
    }

    /// `None` while the key cannot be read, such as after the master key was replaced: players then join
    /// without skins rather than not at all.
    pub(super) async fn signer(&self) -> Option<Arc<Signer>> {
        let signer = self.key().await;
        signer.inspect_err(|error| log::warn(&format!("players have no skins: {}", error.message()))).ok()
    }

    /// The instance's key, made when it is needed for the first time and kept sealed.
    async fn key(&self) -> Result<Arc<Signer>> {
        let signer = self.signer.get_or_try_init(|| async {
            let sealer = self.sealer.as_ref().ok_or_else(|| Error::internal("the master key cannot be loaded"))?;
            let pem = match self.settings.value(KEY).await? {
                Some(sealed) => sealer.open(&sealed)?,
                None => {
                    let made = tokio::task::spawn_blocking(Signer::create).await;
                    let pem = made.map_err(|error| Error::internal(error.to_string()))??;
                    self.settings.set_value(KEY, Some(&sealer.seal(&pem)?)).await?;
                    pem
                }
            };
            Ok::<_, Error>(Arc::new(Signer::read(&pem)?))
        });
        signer.await.cloned()
    }
}
