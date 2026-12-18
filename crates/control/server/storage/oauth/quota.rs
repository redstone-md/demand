//! Total and used space of a drive, read from its own API with the access token.

use serde::Deserialize;
use serde::de::DeserializeOwned;
use voltrs::{Error, Result};

use crate::storage::domain::{Space, StorageKind};

/// Asks the drive's account API how much space the account has.
pub async fn space(http: &oauth2::reqwest::Client, kind: StorageKind, access_token: &str) -> Result<Space> {
    match kind {
        StorageKind::Gdrive => {
            let url = "https://www.googleapis.com/drive/v3/about?fields=storageQuota";
            Ok(google(read(http.get(url).bearer_auth(access_token)).await?))
        }
        StorageKind::Dropbox => {
            let url = "https://api.dropboxapi.com/2/users/get_space_usage";
            Ok(dropbox(read(http.post(url).bearer_auth(access_token)).await?))
        }
        StorageKind::Onedrive => {
            let url = "https://graph.microsoft.com/v1.0/me/drive?$select=quota";
            Ok(onedrive(read(http.get(url).bearer_auth(access_token)).await?))
        }
        StorageKind::YandexDisk => {
            let request = http
                .get("https://cloud-api.yandex.net/v1/disk/")
                .header("authorization", format!("OAuth {access_token}"));
            Ok(yandex(read(request).await?))
        }
        _ => Ok(Space::default()),
    }
}

async fn read<T: DeserializeOwned>(request: oauth2::reqwest::RequestBuilder) -> Result<T> {
    let response = request.header("accept", "application/json").send().await;
    let response = response.map_err(|_| Error::bad_request("the drive did not answer"))?;
    if !response.status().is_success() {
        return Err(Error::bad_request("the drive refused the space request"));
    }
    response.json().await.map_err(|_| Error::bad_request("the drive sent an unexpected answer"))
}

/// Google sends the numbers as strings; an unlimited plan has no `limit`.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GoogleAbout {
    storage_quota: GoogleQuota,
}

#[derive(Deserialize)]
struct GoogleQuota {
    limit: Option<String>,
    usage: Option<String>,
}

pub fn google(about: GoogleAbout) -> Space {
    let number = |text: Option<String>| text.and_then(|text| text.parse().ok());
    Space::of(number(about.storage_quota.limit), number(about.storage_quota.usage))
}

#[derive(Deserialize)]
pub struct DropboxUsage {
    /// The member's own usage.
    used: u64,
    allocation: DropboxAllocation,
}

/// A personal account owns `allocated`; a team shares `allocated` and reports its own `used`, and may cap each
/// member with `user_within_team_space_allocated` (0 for no cap).
#[derive(Deserialize)]
#[serde(tag = ".tag", rename_all = "snake_case")]
enum DropboxAllocation {
    Individual {
        allocated: u64,
    },
    Team {
        used: u64,
        allocated: u64,
        #[serde(default)]
        user_within_team_space_allocated: u64,
    },
    #[serde(other)]
    Other,
}

pub fn dropbox(usage: DropboxUsage) -> Space {
    match usage.allocation {
        DropboxAllocation::Individual { allocated } => Space::of(Some(allocated), Some(usage.used)),
        DropboxAllocation::Team { used, allocated, user_within_team_space_allocated: cap } => {
            let team = Space::of(Some(allocated), Some(used));
            let member = Space::of(Some(cap), Some(usage.used));
            // The member's cap binds only when it leaves less room than the team's shared space.
            if cap > 0 && member.free < team.free { member } else { team }
        }
        DropboxAllocation::Other => Space::of(None, Some(usage.used)),
    }
}

#[derive(Deserialize)]
pub struct OneDrive {
    quota: OneDriveQuota,
}

#[derive(Deserialize)]
struct OneDriveQuota {
    total: Option<u64>,
    used: Option<u64>,
    remaining: Option<u64>,
}

pub fn onedrive(drive: OneDrive) -> Space {
    let quota = drive.quota;
    Space { free: quota.remaining, ..Space::of(quota.total, quota.used) }
}

#[derive(Deserialize)]
pub struct YandexDisk {
    total_space: Option<u64>,
    used_space: Option<u64>,
}

pub fn yandex(disk: YandexDisk) -> Space {
    Space::of(disk.total_space, disk.used_space)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse<T: DeserializeOwned>(json: &str) -> T {
        serde_json::from_str(json).expect("valid sample")
    }

    #[test]
    fn each_drive_answer_becomes_total_used_and_free() {
        let google_full = google(parse(r#"{"storageQuota":{"limit":"100","usage":"40","usageInDrive":"30"}}"#));
        assert_eq!(google_full, Space { total: Some(100), used: Some(40), free: Some(60) });
        let google_unlimited = google(parse(r#"{"storageQuota":{"usage":"40"}}"#));
        assert_eq!(google_unlimited.free, None);
        let team = dropbox(parse(r#"{"used":10,"allocation":{".tag":"team","allocated":50,"used":30}}"#));
        assert_eq!(team, Space { total: Some(50), used: Some(30), free: Some(20) });
        let capped = r#"{"used":10,"allocation":{".tag":"team","allocated":50,"used":30,"user_within_team_space_allocated":15}}"#;
        assert_eq!(dropbox(parse(capped)).free, Some(5));
        let own = dropbox(parse(r#"{"used":10,"allocation":{".tag":"individual","allocated":50}}"#));
        assert_eq!(own.free, Some(40));
        let drive = onedrive(parse(r#"{"quota":{"total":100,"used":20,"remaining":70,"deleted":10}}"#));
        assert_eq!(drive.free, Some(70));
        assert_eq!(yandex(parse(r#"{"total_space":100,"used_space":99,"trash_size":1}"#)).free, Some(1));
    }
}
