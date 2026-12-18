//! Keys for an S3 bucket or Demand storage.

use anyhow::Result;
use demand_backup_core::S3Location;

use crate::cli::Credentials;
use crate::console::Prompter;
use crate::kit::KitTarget;

pub fn keys(target: &KitTarget, credentials: &Credentials, prompter: &Prompter) -> Result<S3Location> {
    if target.is_managed() && credentials.access_key_id.is_none() {
        // Demand issued short-lived keys per job; with Demand gone only its operator can grant read access.
        eprintln!(
            "This kit is for Demand storage. Ask the Demand operator for keys that can read \
             s3://{}/{}/ and enter them below.",
            target.bucket,
            target.root.trim_matches('/'),
        );
    }
    let access_key_id = match &credentials.access_key_id {
        Some(key) => key.clone(),
        None => prompter.text("Access key id", None, "--access-key-id or DEMAND_RESTORE_ACCESS_KEY_ID")?,
    };
    let secret_access_key = match &credentials.secret_access_key {
        Some(secret) => secret.clone(),
        None => prompter.secret("Secret access key", false, "DEMAND_RESTORE_SECRET_ACCESS_KEY")?,
    };
    let session_token = match &credentials.session_token {
        Some(token) => token.clone(),
        // Only temporary keys have a token; scripted runs without one go on without asking.
        None if prompter.interactive() => {
            prompter.secret("Session token (Enter if none)", true, "DEMAND_RESTORE_SESSION_TOKEN")?
        }
        None => String::new(),
    };
    Ok(S3Location {
        endpoint: target.endpoint.clone(),
        region: target.region.clone(),
        bucket: target.bucket.clone(),
        root: String::new(),
        access_key_id,
        secret_access_key,
        session_token,
    })
}
