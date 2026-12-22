//! Modrinth's API v2, called only from the control plane so its User-Agent, rate limit and cache live in
//! one place. Answers are cached in memory: searches for two minutes, everything else for ten.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use moka::sync::Cache;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use voltrs::{Error, Result};

use crate::plugins::domain::{Project, SearchPage, Version};

const API: &str = "https://api.modrinth.com/v2";
/// Modrinth asks every client to name itself and a way to reach its authors.
const USER_AGENT: &str = concat!("redstone-md/demand/", env!("CARGO_PKG_VERSION"), " (github.com/redstone-md/demand)");
const TIMEOUT: Duration = Duration::from_secs(15);
/// Keeps URLs of bulk lookups short.
const CHUNK: usize = 100;
/// The longest wait for the rate limit to reset; Modrinth's window is one minute.
const MAX_WAIT: Duration = Duration::from_secs(60);
const UNREACHABLE: &str = "Modrinth cannot be reached right now; try again in a minute.";

/// What the last answer said about the rate limit.
#[derive(Default)]
struct Budget {
    remaining: Option<u64>,
    reset: Option<Instant>,
}

pub struct Modrinth {
    http: Client,
    budget: Mutex<Budget>,
    searches: Cache<String, Arc<Value>>,
    answers: Cache<String, Arc<Value>>,
}

impl Default for Modrinth {
    fn default() -> Self {
        Self::new()
    }
}

impl Modrinth {
    pub fn new() -> Self {
        let http = Client::builder().user_agent(USER_AGENT).timeout(TIMEOUT).build().unwrap_or_default();
        Self {
            http,
            budget: Mutex::default(),
            searches: Cache::builder().max_capacity(500).time_to_live(Duration::from_secs(120)).build(),
            answers: Cache::builder().max_capacity(20_000).time_to_live(Duration::from_secs(600)).build(),
        }
    }

    /// One page of `/search`; `facets` is the JSON the domain builds.
    pub async fn search(&self, query: &str, facets: &str, index: &str, offset: u64, limit: u64) -> Result<SearchPage> {
        let mut params = vec![
            ("facets", facets.to_owned()),
            ("index", index.to_owned()),
            ("offset", offset.to_string()),
            ("limit", limit.to_string()),
        ];
        if !query.is_empty() {
            params.push(("query", query.to_owned()));
        }
        let key = format!("search?{params:?}");
        let value = self.cached(&self.searches, key, || self.http.get(format!("{API}/search")).query(&params)).await?;
        decode(&value)
    }

    /// A project by id or slug.
    pub async fn project(&self, id: &str) -> Result<Project> {
        let path = format!("{API}/project/{}", segment(id)?);
        let value = self.cached(&self.answers, path.clone(), || self.http.get(&path)).await?;
        decode(&value)
    }

    /// Any other record, by its path below the API's root and the parts of it that come from outside.
    pub async fn lookup<T: DeserializeOwned>(&self, kind: &str, id: &str, rest: &str) -> Result<T> {
        let path = format!("{API}/{kind}/{}{rest}", segment(id)?);
        let value = self.cached(&self.answers, path.clone(), || self.http.get(&path)).await?;
        decode(&value)
    }

    /// Projects by id, in chunks; unknown ids are left out.
    pub async fn projects(&self, ids: &[String]) -> Result<Vec<Project>> {
        let mut projects = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(CHUNK) {
            let list = serde_json::to_string(chunk).unwrap_or_default();
            let key = format!("projects?{list}");
            let value = self
                .cached(&self.answers, key, || self.http.get(format!("{API}/projects")).query(&[("ids", &list)]))
                .await?;
            projects.extend(decode::<Vec<Project>>(&value)?);
        }
        Ok(projects)
    }

    /// Every version of a project for `loaders`, newest first. The list is flat JSON: Modrinth ignores a
    /// nested one and returns every platform.
    pub async fn versions(&self, project: &str, loaders: &[&str]) -> Result<Vec<Version>> {
        let path = format!("{API}/project/{}/version", segment(project)?);
        let loaders = serde_json::to_string(loaders).unwrap_or_default();
        let key = format!("{path}?{loaders}");
        let value = self.cached(&self.answers, key, || self.http.get(&path).query(&[("loaders", &loaders)])).await?;
        decode(&value)
    }

    pub async fn version(&self, id: &str) -> Result<Version> {
        let path = format!("{API}/version/{}", segment(id)?);
        let value = self.cached(&self.answers, path.clone(), || self.http.get(&path)).await?;
        decode(&value)
    }

    /// The versions files with these SHA-1 digests belong to; files Modrinth does not know are absent.
    pub async fn by_hashes(&self, hashes: &[String]) -> Result<HashMap<String, Version>> {
        self.per_hash("files", hashes, |missing| {
            self.http.post(format!("{API}/version_files")).json(&json!({ "hashes": missing, "algorithm": "sha1" }))
        })
        .await
    }

    /// For each SHA-1 digest, the newest version of its project for these loaders and game versions.
    pub async fn latest(
        &self,
        hashes: &[String],
        loaders: &[&str],
        game_versions: &[String],
    ) -> Result<HashMap<String, Version>> {
        let scope = format!("latest:{loaders:?}:{game_versions:?}");
        self.per_hash(&scope, hashes, |missing| {
            let body =
                json!({ "hashes": missing, "algorithm": "sha1", "loaders": loaders, "game_versions": game_versions });
            self.http.post(format!("{API}/version_files/update")).json(&body)
        })
        .await
    }

    /// A bulk lookup keyed by hash, cached per hash so a new jar does not refetch the others.
    async fn per_hash(
        &self,
        scope: &str,
        hashes: &[String],
        request: impl Fn(&[String]) -> RequestBuilder,
    ) -> Result<HashMap<String, Version>> {
        let key = |hash: &str| format!("{scope}:{hash}");
        let missing: Vec<String> =
            hashes.iter().filter(|hash| !self.answers.contains_key(&key(hash))).cloned().collect();
        for chunk in missing.chunks(CHUNK) {
            let answer = self.send(|| request(chunk)).await?;
            for hash in chunk {
                // A hash Modrinth does not know is cached as null, so a manual jar is not asked about again.
                let found = answer.get(hash).cloned().unwrap_or(Value::Null);
                self.answers.insert(key(hash), Arc::new(found));
            }
        }
        let mut found = HashMap::new();
        for hash in hashes {
            if let Some(value) = self.answers.get(&key(hash)).filter(|value| !value.is_null()) {
                found.insert(hash.clone(), decode(&value)?);
            }
        }
        Ok(found)
    }

    async fn cached(
        &self,
        cache: &Cache<String, Arc<Value>>,
        key: String,
        request: impl Fn() -> RequestBuilder,
    ) -> Result<Arc<Value>> {
        if let Some(value) = cache.get(&key) {
            return Ok(value);
        }
        let value = Arc::new(self.send(request).await?);
        cache.insert(key, value.clone());
        Ok(value)
    }

    /// Sends a request within the rate limit, waiting for the reset after a 429 and trying once more.
    async fn send(&self, request: impl Fn() -> RequestBuilder) -> Result<Value> {
        for attempt in 0..2 {
            self.wait_turn().await;
            let response = request().send().await.map_err(|_| unreachable())?;
            self.record(response.headers());
            match response.status() {
                StatusCode::TOO_MANY_REQUESTS if attempt == 0 => {
                    let wait = reset_after(response.headers()).unwrap_or(Duration::from_secs(5));
                    tokio::time::sleep(wait.min(MAX_WAIT)).await;
                }
                StatusCode::NOT_FOUND => return Err(Error::not_found()),
                status if status.is_success() => return response.json().await.map_err(|_| unreachable()),
                _ => return Err(unreachable()),
            }
        }
        Err(unreachable())
    }

    async fn wait_turn(&self) {
        let wait = {
            let budget = self.budget.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            match (budget.remaining, budget.reset) {
                (Some(0), Some(reset)) => reset.checked_duration_since(Instant::now()),
                _ => None,
            }
        };
        if let Some(wait) = wait {
            tokio::time::sleep(wait.min(MAX_WAIT)).await;
        }
    }

    fn record(&self, headers: &reqwest::header::HeaderMap) {
        let remaining = header(headers, "x-ratelimit-remaining");
        let mut budget = self.budget.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if remaining.is_some() {
            budget.remaining = remaining;
            budget.reset = reset_after(headers).map(|wait| Instant::now() + wait);
        }
    }
}

fn header(headers: &reqwest::header::HeaderMap, name: &str) -> Option<u64> {
    headers.get(name)?.to_str().ok()?.trim().parse().ok()
}

fn reset_after(headers: &reqwest::header::HeaderMap) -> Option<Duration> {
    header(headers, "x-ratelimit-reset").map(Duration::from_secs)
}

/// An id or slug as one URL path segment.
fn segment(id: &str) -> Result<&str> {
    let valid =
        !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    valid.then_some(id).ok_or_else(|| Error::bad_request("Unknown project or version."))
}

fn decode<T: DeserializeOwned>(value: &Value) -> Result<T> {
    T::deserialize(value).map_err(|_| unreachable())
}

fn unreachable() -> Error {
    Error::new(StatusCode::BAD_GATEWAY, UNREACHABLE).public()
}
