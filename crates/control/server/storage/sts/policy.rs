//! The session policy that narrows the role's rights to one account's folder of the managed bucket.

use serde_json::json;

/// Allows reading, writing and deleting objects under `<bucket>/<account id>/`, and listing only that
/// prefix. AWS grants the intersection of the role's policy and this one, so the agent holding these keys
/// cannot reach another account's repositories whatever the role itself allows.
pub fn session_policy(bucket: &str, account_id: &str) -> String {
    let objects = format!("arn:aws:s3:::{bucket}/{account_id}/*");
    let policy = json!({
        "Version": "2012-10-17",
        "Statement": [
            {
                "Effect": "Allow",
                "Action": ["s3:GetObject", "s3:PutObject", "s3:DeleteObject", "s3:AbortMultipartUpload"],
                "Resource": [objects],
            },
            {
                "Effect": "Allow",
                "Action": ["s3:ListBucket"],
                "Resource": [format!("arn:aws:s3:::{bucket}")],
                "Condition": { "StringLike": { "s3:prefix": [format!("{account_id}/*")] } },
            },
        ],
    });
    policy.to_string()
}

/// A role session name AWS accepts: at most 64 of `[A-Za-z0-9+=,.@_-]`; it shows the account in CloudTrail.
pub fn session_name(account_id: &str) -> String {
    let allowed = |c: &char| c.is_ascii_alphanumeric() || "+=,.@_-".contains(*c);
    format!("demand-{}", account_id.chars().filter(allowed).collect::<String>()).chars().take(64).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_session_policy_reaches_only_the_accounts_folder() {
        let policy: serde_json::Value = serde_json::from_str(&session_policy("demand", "acc-1")).unwrap();
        let statements = policy["Statement"].as_array().unwrap();
        assert_eq!(statements.len(), 2);
        assert_eq!(statements[0]["Resource"], json!(["arn:aws:s3:::demand/acc-1/*"]));
        assert_eq!(statements[1]["Action"], json!(["s3:ListBucket"]));
        assert_eq!(statements[1]["Resource"], json!(["arn:aws:s3:::demand"]));
        assert_eq!(statements[1]["Condition"]["StringLike"]["s3:prefix"], json!(["acc-1/*"]));
        assert!(statements.iter().all(|statement| statement["Effect"] == "Allow"));
        assert_eq!(session_name("a/b c"), "demand-abc");
    }
}
