//! The parts of Cloudflare's API v4 JSON that Demand reads and writes.

use std::net::IpAddr;

use serde::{Deserialize, Serialize};

use crate::domains::domain::{DesiredRecord, ExistingRecord, RecordData, TTL};

/// Every answer: `success`, the errors when it is false, and the result.
#[derive(Deserialize)]
pub struct Envelope<T> {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub errors: Vec<ApiMessage>,
    pub result: Option<T>,
    pub result_info: Option<ResultInfo>,
}

#[derive(Deserialize)]
pub struct ApiMessage {
    #[serde(default)]
    pub code: i64,
    #[serde(default)]
    pub message: String,
}

#[derive(Deserialize)]
pub struct ResultInfo {
    #[serde(default)]
    pub page: u32,
    #[serde(default)]
    pub total_pages: u32,
}

#[derive(Deserialize)]
pub struct Zone {
    pub id: String,
    pub name: String,
}

/// The `data` of an SRV record.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SrvData {
    pub priority: u16,
    pub weight: u16,
    pub port: u16,
    pub target: String,
}

/// A DNS record as Cloudflare returns it.
#[derive(Deserialize)]
pub struct Record {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub ttl: u32,
    #[serde(default)]
    pub proxied: bool,
    pub comment: Option<String>,
    /// Shaped by the record's type, such as CAA's flags, tag and value; read only for SRV.
    pub data: Option<serde_json::Value>,
    /// SRV answers carry the priority here, and only weight, port and target in `content`.
    pub priority: Option<u16>,
}

impl From<Record> for ExistingRecord {
    fn from(record: Record) -> Self {
        let data = match record.kind.as_str() {
            "A" | "AAAA" => record.content.parse::<IpAddr>().ok().map(RecordData::Address),
            "SRV" => srv(&record),
            "NS" => Some(RecordData::NameServer(record.content.trim_end_matches('.').to_ascii_lowercase())),
            _ => None,
        };
        Self {
            id: record.id,
            kind: record.kind,
            name: record.name,
            data,
            ttl: record.ttl,
            proxied: record.proxied,
            comment: record.comment,
        }
    }
}

/// An SRV record from `data`, or else from `content` with or without the priority in it.
fn srv(record: &Record) -> Option<RecordData> {
    let structured = record.data.clone().and_then(|data| serde_json::from_value::<SrvData>(data).ok());
    let data = match structured {
        Some(data) => data,
        None => {
            let parts: Vec<&str> = record.content.split_whitespace().collect();
            let (priority, rest) = match parts.len() {
                4 => (parts[0].parse().ok()?, &parts[1..]),
                3 => (record.priority.unwrap_or_default(), &parts[..]),
                _ => return None,
            };
            SrvData { priority, weight: rest[0].parse().ok()?, port: rest[1].parse().ok()?, target: rest[2].to_owned() }
        }
    };
    Some(RecordData::Srv {
        priority: data.priority,
        weight: data.weight,
        port: data.port,
        target: data.target.trim_end_matches('.').to_ascii_lowercase(),
    })
}

/// The body of a create or overwrite. Proxying is off: game traffic is not HTTP.
#[derive(Debug, Serialize)]
pub struct RecordBody {
    #[serde(rename = "type")]
    pub kind: &'static str,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<SrvData>,
    /// Only address records may be proxied, so only they say so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proxied: Option<bool>,
    pub ttl: u32,
    pub comment: String,
}

impl RecordBody {
    pub fn new(record: &DesiredRecord, comment: &str) -> Self {
        let (content, data, proxied) = match &record.data {
            RecordData::Address(ip) => (Some(ip.to_string()), None, Some(false)),
            RecordData::NameServer(host) => (Some(host.clone()), None, None),
            RecordData::Srv { priority, weight, port, target } => {
                let data = SrvData { priority: *priority, weight: *weight, port: *port, target: target.clone() };
                (None, Some(data), None)
            }
        };
        Self {
            kind: record.data.kind(),
            name: record.name.clone(),
            content,
            data,
            proxied,
            ttl: TTL,
            comment: comment.to_owned(),
        }
    }
}

/// The id Cloudflare gave a new record.
#[derive(Deserialize)]
pub struct Created {
    pub id: String,
}
