//! Downloads egg files for import by URL.

use std::time::Duration;

use url::Url;
use voltrs::{Error, Result};

use crate::app::ResultExt;

/// The largest egg accepted; real eggs are under 100 KiB.
pub const MAX_EGG_BYTES: usize = 1024 * 1024;

/// HTTPS client for egg files, with a size cap and a timeout.
pub struct EggFetcher {
    client: reqwest::Client,
}

impl EggFetcher {
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .redirect(reqwest::redirect::Policy::limited(3))
            .https_only(true)
            .build()
            .or_internal("cannot build the HTTP client")?;
        Ok(Self { client })
    }

    /// The text of the egg at `address`. GitHub page links are read from raw.githubusercontent.com.
    pub async fn fetch(&self, address: &str) -> Result<String> {
        let url = raw_url(address)?;
        let mut response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|error| Error::bad_request(format!("cannot download the egg: {error}")))?;
        if !response.status().is_success() {
            return Err(Error::bad_request(format!("the egg URL answered {}", response.status())));
        }
        let mut body = Vec::new();
        while let Some(chunk) =
            response.chunk().await.map_err(|error| Error::bad_request(format!("download failed: {error}")))?
        {
            if body.len() + chunk.len() > MAX_EGG_BYTES {
                return Err(Error::bad_request("the egg is larger than 1 MiB"));
            }
            body.extend_from_slice(&chunk);
        }
        String::from_utf8(body).map_err(|_| Error::bad_request("the egg is not UTF-8 text"))
    }
}

/// Validates the address and turns `github.com/<owner>/<repo>/blob/<ref>/<path>` into its raw file URL.
fn raw_url(address: &str) -> Result<Url> {
    let url = Url::parse(address.trim()).map_err(|_| Error::validation([("url", "Enter a full https:// URL")]))?;
    if url.scheme() != "https" {
        return Err(Error::validation([("url", "Only https:// URLs are fetched")]));
    }
    if url.host_str() != Some("github.com") {
        return Ok(url);
    }
    let parts: Vec<&str> = url.path().trim_start_matches('/').splitn(4, '/').collect();
    match parts.as_slice() {
        [owner, repo, "blob", rest] => Url::parse(&format!("https://raw.githubusercontent.com/{owner}/{repo}/{rest}"))
            .map_err(|_| Error::validation([("url", "Cannot read this GitHub link")])),
        _ => Ok(url),
    }
}

#[cfg(test)]
mod tests {
    use super::raw_url;

    #[test]
    fn github_blob_links_point_at_the_raw_file() {
        let url = raw_url("https://github.com/pelican-eggs/minecraft/blob/main/java/paper/egg-paper.json").unwrap();
        assert_eq!(
            url.as_str(),
            "https://raw.githubusercontent.com/pelican-eggs/minecraft/main/java/paper/egg-paper.json"
        );
    }
}
