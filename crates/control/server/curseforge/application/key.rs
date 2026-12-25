//! The instance's API key: from the environment, else sealed in the instance settings, else the build's.

use voltrs::{Error, Result};

use super::{CurseForgeService, NO_KEY, failure};
use crate::curseforge::domain::KeySource;
use crate::curseforge::infrastructure::ApiError;

const SETTING: &str = "curseforge_api_key";
const MAX_KEY: usize = 200;
const FROM_ENVIRONMENT: &str = "The CurseForge key is set with CURSEFORGE_API_KEY on the server; change it there.";
const NO_SEALER: &str = "The key cannot be stored: this instance's master key cannot be loaded. See the server log.";

impl CurseForgeService {
    pub async fn key_source(&self) -> Result<KeySource> {
        if self.environment.is_some() {
            return Ok(KeySource::Environment);
        }
        let stored = self.settings.value(SETTING).await?.is_some();
        Ok(match self.built_in {
            _ if stored => KeySource::Stored,
            Some(_) => KeySource::BuiltIn,
            None => KeySource::None,
        })
    }

    /// Whether CurseForge can be asked at all.
    pub async fn ready(&self) -> Result<bool> {
        Ok(self.key_source().await? != KeySource::None)
    }

    /// Checks `key` with the API, then stores it sealed.
    pub async fn save_key(&self, key: &str) -> Result<()> {
        if self.environment.is_some() {
            return Err(Error::bad_request(FROM_ENVIRONMENT));
        }
        let refused = |text: &str| Error::validation([("key", text.to_owned())]);
        let key = key.trim();
        if key.is_empty() || key.len() > MAX_KEY || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(refused("Paste the API key as CurseForge shows it."));
        }
        match self.api.check(key).await {
            Ok(()) => {}
            Err(ApiError::Refused) => return Err(refused("CurseForge does not accept this key.")),
            Err(error) => return Err(failure(error)),
        }
        let sealer = self.sealer.as_ref().ok_or_else(|| Error::internal(NO_SEALER))?;
        self.settings.set_value(SETTING, Some(&sealer.seal(key)?)).await
    }

    pub async fn forget_key(&self) -> Result<()> {
        self.settings.set_value(SETTING, None).await
    }

    pub(super) async fn key(&self) -> Result<String> {
        if let Some(key) = &self.environment {
            return Ok(key.clone());
        }
        let Some(sealed) = self.settings.value(SETTING).await? else {
            return self.built_in.map(str::to_owned).ok_or_else(|| Error::bad_request(NO_KEY));
        };
        self.sealer.as_ref().ok_or_else(|| Error::internal(NO_SEALER))?.open(&sealed)
    }
}
