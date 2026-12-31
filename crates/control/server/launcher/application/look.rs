//! The launcher's look and news, kept with the instance's settings.

use serde::Serialize;
use serde::de::DeserializeOwned;
use voltrs::{Error, Result};

use super::LauncherService;
use crate::app::now;
use crate::launcher::domain::{LauncherLink, Look, LookPicture, MAX_NEWS, Palette, Post};

const LOOK: &str = "launcher_look";
const NEWS: &str = "launcher_news";

impl LauncherService {
    pub async fn look(&self) -> Result<Look> {
        self.kept_setting(LOOK).await
    }

    /// Changes everything but the pictures.
    pub async fn set_look(&self, name: String, palette: Palette, links: Vec<LauncherLink>) -> Result<Look> {
        let _one = self.look_lock.lock().await;
        let look = Look { name, palette, links, ..self.look().await? }.checked()?;
        self.keep_setting(LOOK, &look).await?;
        Ok(look)
    }

    pub async fn set_look_picture(&self, picture: LookPicture, url: Option<String>) -> Result<Look> {
        let _one = self.look_lock.lock().await;
        let mut look = self.look().await?;
        match picture {
            LookPicture::Logo => look.logo_url = url,
            LookPicture::Background => look.background_url = url,
        }
        self.keep_setting(LOOK, &look).await?;
        Ok(look)
    }

    /// Newest first.
    pub async fn news(&self) -> Result<Vec<Post>> {
        self.kept_setting(NEWS).await
    }

    /// Adds a post, or changes the one with `id`, which keeps its date.
    pub async fn publish(&self, id: Option<i64>, title: String, body: String) -> Result<Vec<Post>> {
        let _one = self.look_lock.lock().await;
        let mut news = self.news().await?;
        match id {
            Some(id) => {
                let post = news.iter_mut().find(|post| post.id == id).ok_or_else(Error::not_found)?;
                *post = Post { title, body, ..post.clone() }.checked()?;
            }
            None => {
                let id = news.iter().map(|post| post.id).max().unwrap_or_default().max(now()) + 1;
                news.insert(0, Post { id, title, body, published_at: now(), image_url: None }.checked()?);
                news.truncate(MAX_NEWS);
            }
        }
        self.keep_setting(NEWS, &news).await?;
        Ok(news)
    }

    pub async fn set_post_picture(&self, id: i64, url: Option<String>) -> Result<Vec<Post>> {
        let _one = self.look_lock.lock().await;
        let mut news = self.news().await?;
        news.iter_mut().find(|post| post.id == id).ok_or_else(Error::not_found)?.image_url = url;
        self.keep_setting(NEWS, &news).await?;
        Ok(news)
    }

    pub async fn unpublish(&self, id: i64) -> Result<Vec<Post>> {
        let _one = self.look_lock.lock().await;
        let mut news = self.news().await?;
        news.retain(|post| post.id != id);
        self.keep_setting(NEWS, &news).await?;
        Ok(news)
    }

    /// The setting, or its default when it was never set or is of a form this version does not know.
    async fn kept_setting<T: Default + DeserializeOwned>(&self, key: &str) -> Result<T> {
        let stored = self.settings.value(key).await?;
        Ok(stored.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default())
    }

    async fn keep_setting<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        let text = serde_json::to_string(value).map_err(|error| Error::internal(error.to_string()))?;
        self.settings.set_value(key, Some(&text)).await
    }
}
