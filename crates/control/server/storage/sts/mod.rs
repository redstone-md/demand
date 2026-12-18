//! Short-lived keys for Demand storage. Control keeps the operator's keys and asks STS to assume
//! `DEMAND_STORAGE_ROLE_ARN` with a session policy for one account's folder; agents only ever get the result.

mod policy;

use aws_sdk_sts::Client;
use aws_sdk_sts::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_sts::error::DisplayErrorContext;
use voltrs::{Error, Result, log};

use crate::storage::config::ManagedBucket;

pub use policy::session_policy;

/// One hour: the longest AWS allows for a chained role and the default role maximum; a job gets fresh keys.
const SESSION_SECONDS: i32 = 3600;
const DEFAULT_REGION: &str = "us-east-1";

/// Temporary keys limited to one account's folder.
pub struct ScopedKeys {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: String,
}

pub struct Issuer {
    client: Client,
    role_arn: String,
    bucket: String,
}

impl Issuer {
    /// Signs with the operator's keys; a custom endpoint (MinIO, for one) serves STS on the S3 endpoint.
    pub fn new(managed: &ManagedBucket) -> Self {
        let keys = Credentials::new(&managed.access_key_id, &managed.secret_access_key, None, None, "demand-storage");
        let region = if managed.region.is_empty() { DEFAULT_REGION } else { &managed.region };
        let mut config = aws_sdk_sts::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(region.to_owned()))
            .credentials_provider(keys);
        if !managed.endpoint.is_empty() {
            config = config.endpoint_url(managed.endpoint.trim_end_matches('/'));
        }
        Self {
            client: Client::from_conf(config.build()),
            role_arn: managed.role_arn.clone(),
            bucket: managed.bucket.clone(),
        }
    }

    /// Fresh keys for `account_id`'s folder; asked for each job, check and list so each gets the full hour.
    pub async fn scoped(&self, account_id: &str) -> Result<ScopedKeys> {
        let answer = self
            .client
            .assume_role()
            .role_arn(&self.role_arn)
            .role_session_name(policy::session_name(account_id))
            .policy(session_policy(&self.bucket, account_id))
            .duration_seconds(SESSION_SECONDS)
            .send()
            .await
            .map_err(|error| {
                log::error(&format!("Demand storage: AssumeRole failed: {}", DisplayErrorContext(&error)));
                Error::bad_request("Demand storage is unavailable right now. Try again later.")
            })?;
        let keys = answer.credentials().ok_or_else(|| Error::internal("STS answered without keys"))?;
        Ok(ScopedKeys {
            access_key_id: keys.access_key_id().to_owned(),
            secret_access_key: keys.secret_access_key().to_owned(),
            session_token: keys.session_token().to_owned(),
        })
    }
}
