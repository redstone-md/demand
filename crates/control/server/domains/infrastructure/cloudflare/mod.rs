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
/// A name holds a handful of records; 100 is the most Cloudflare returns per page.
const RECORDS_PER_PAGE: u32 = 100;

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
        let mut zones = Vec::new();
        for page in 1..=MAX_ZONE_PAGES {
            let request = self.request(Method::GET, "/zones").query(&[("per_page", ZONES_PER_PAGE), ("page", page)]);
            let (batch, info): (Vec<Zone>, _) = self.send(request).await?;
            zones.extend(batch.into_iter().map(|zone| ZoneInfo { id: zone.id, name: zone.name }));
            if info.is_none_or(|info| info.page >= info.total_pages) {
                break;
            }
        }
        Ok(zones)
    }

    async fn records(&self, zone_id: &str, name: &str) -> Result<Vec<ExistingRecord>, DnsError> {
        let path = format!("/zones/{}/dns_records", segment(zone_id)?);
        let per_page = RECORDS_PER_PAGE.to_string();
        let request = self.request(Method::GET, &path).query(&[("name", name), ("per_page", per_page.as_str())]);
        let (records, _): (Vec<Record>, _) = self.send(request).await?;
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
