//! Cloudflare DNS through its API v4, with a token scoped to Zone:DNS:Edit (and Zone:Read to list zones).

#[cfg(test)]
mod tests;
mod types;

use async_trait::async_trait;
use reqwest::{Method, RequestBuilder, StatusCode};
use serde::de::DeserializeOwned;

use crate::domains::domain::{DesiredRecord, DnsError, DnsProvider, ExistingRecord, ZoneInfo};
use types::{Created, Envelope, Record, RecordBody, ResultInfo, Zone};

pub const API: &str = "https://api.cloudflare.com/client/v4";
/// Zones are listed 50 at a time; an account with more than 1000 is not one Demand serves.
const ZONES_PER_PAGE: u32 = 50;
const MAX_ZONE_PAGES: u32 = 20;
/// 100 is the most Cloudflare returns per page; a name rarely holds more, but every page is read so a
/// record on a later one is never taken for missing.
const RECORDS_PER_PAGE: u32 = 100;
const MAX_RECORD_PAGES: u32 = 50;

pub struct Cloudflare {
    http: reqwest::Client,
    base: String,
    token: String,
}

impl Cloudflare {
    /// A client for the API at `base`, such as `API` or a local mock in tests.
    pub fn new(http: reqwest::Client, base: &str, token: &str) -> Self {
        Self { http, base: base.trim_end_matches('/').to_owned(), token: token.to_owned() }
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.http.request(method, format!("{}{path}", self.base)).bearer_auth(&self.token)
    }

    /// Every item of a listing, page by page until `result_info` says it was the last, at most `max_pages`.
    async fn pages<T: DeserializeOwned>(
        &self,
        path: &str,
        filter: &[(&str, &str)],
        per_page: u32,
        max_pages: u32,
    ) -> Result<Vec<T>, DnsError> {
        let mut items = Vec::new();
        for page in 1..=max_pages {
            let paging = [("per_page", per_page.to_string()), ("page", page.to_string())];
            let request = self.request(Method::GET, path).query(filter).query(&paging);
            let (batch, info): (Vec<T>, _) = self.send(request).await?;
            items.extend(batch);
            if info.is_none_or(|info| info.page >= info.total_pages) {
                break;
            }
        }
        Ok(items)
    }

    /// Sends the request and returns the result of a successful answer.
    async fn send<T: DeserializeOwned>(&self, request: RequestBuilder) -> Result<(T, Option<ResultInfo>), DnsError> {
        let response = request.send().await.map_err(|error| DnsError::Unavailable(error.to_string()))?;
        let status = response.status();
        let envelope: Envelope<T> = match response.json().await {
            Ok(envelope) => envelope,
            Err(_) if status == StatusCode::NOT_FOUND => return Err(DnsError::NotFound),
            Err(error) => return Err(DnsError::Unavailable(format!("{status}: {error}"))),
        };
        let messages = || {
            let text: Vec<String> =
                envelope.errors.iter().map(|error| format!("{} ({})", error.message, error.code)).collect();
            if text.is_empty() { status.to_string() } else { text.join("; ") }
        };
        match status {
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(DnsError::Denied(messages())),
            StatusCode::NOT_FOUND => Err(DnsError::NotFound),
            _ if !status.is_success() || !envelope.success => Err(DnsError::Rejected(messages())),
            _ => match envelope.result {
                Some(result) => Ok((result, envelope.result_info)),
                None => Err(DnsError::Unavailable("the answer had no result".into())),
            },
        }
    }
}

#[async_trait]
impl DnsProvider for Cloudflare {
    async fn zones(&self) -> Result<Vec<ZoneInfo>, DnsError> {
        let zones: Vec<Zone> = self.pages("/zones", &[], ZONES_PER_PAGE, MAX_ZONE_PAGES).await?;
        Ok(zones.into_iter().map(|zone| ZoneInfo { id: zone.id, name: zone.name }).collect())
    }

    async fn records(&self, zone_id: &str, name: &str) -> Result<Vec<ExistingRecord>, DnsError> {
        let path = format!("/zones/{}/dns_records", segment(zone_id)?);
        let records: Vec<Record> = self.pages(&path, &[("name", name)], RECORDS_PER_PAGE, MAX_RECORD_PAGES).await?;
        Ok(records.into_iter().map(ExistingRecord::from).collect())
    }

    async fn record(&self, zone_id: &str, id: &str) -> Result<Option<ExistingRecord>, DnsError> {
        let path = format!("/zones/{}/dns_records/{}", segment(zone_id)?, segment(id)?);
        match self.send::<Record>(self.request(Method::GET, &path)).await {
            Ok((record, _)) => Ok(Some(record.into())),
            Err(DnsError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    async fn create(&self, zone_id: &str, record: &DesiredRecord, comment: &str) -> Result<String, DnsError> {
        let path = format!("/zones/{}/dns_records", segment(zone_id)?);
        let request = self.request(Method::POST, &path).json(&RecordBody::new(record, comment));
        let (created, _): (Created, _) = self.send(request).await?;
        Ok(created.id)
    }

    async fn update(&self, zone_id: &str, id: &str, record: &DesiredRecord, comment: &str) -> Result<(), DnsError> {
        let path = format!("/zones/{}/dns_records/{}", segment(zone_id)?, segment(id)?);
        let request = self.request(Method::PUT, &path).json(&RecordBody::new(record, comment));
        self.send::<serde_json::Value>(request).await.map(drop)
    }

    async fn delete(&self, zone_id: &str, id: &str) -> Result<(), DnsError> {
        let path = format!("/zones/{}/dns_records/{}", segment(zone_id)?, segment(id)?);
        match self.send::<serde_json::Value>(self.request(Method::DELETE, &path)).await {
            // Gone already is what a delete wants.
            Ok(_) | Err(DnsError::NotFound) => Ok(()),
            Err(error) => Err(error),
        }
    }
}

/// Cloudflare ids are hex; anything else would change the path, so it is refused.
fn segment(id: &str) -> Result<&str, DnsError> {
    if !id.is_empty() && id.chars().all(|char| char.is_ascii_alphanumeric()) {
        Ok(id)
    } else {
        Err(DnsError::Rejected(format!("{id:?} is not a Cloudflare id")))
    }
}
