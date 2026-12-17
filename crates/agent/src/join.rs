//! `demand-agent join`: trades a one-time token for this machine's certificate.

use anyhow::{Context, Result, bail};
use demand_protocol::JoinToken;
use demand_protocol::v1::EnrolRequest;
use demand_protocol::v1::gateway_client::GatewayClient;
use rcgen::{CertificateParams, DnType, KeyPair};

use crate::state::{Enrolment, StateDir};
use crate::tls::{self, ClientIdentity, Trust};

pub async fn join(gateway: &str, token: &str, state: &StateDir) -> Result<Enrolment> {
    if state.is_enrolled() {
        bail!("this machine is already enrolled; remove {} to enrol it again", state.path().display());
    }
    let token = JoinToken::parse(token).context("this is not a Demand enrolment token")?;
    let gateway = gateway.trim_end_matches('/').to_owned();
    let key = KeyPair::generate()?;
    let mut params = CertificateParams::new(Vec::<String>::new())?;
    params.distinguished_name.push(DnType::CommonName, hostname());
    let csr_pem = params.serialize_request(&key)?.pem()?;

    let channel = tls::channel(&gateway, Trust::Fingerprint(token.authority_sha256.clone()), None).await?;
    let response = GatewayClient::new(channel)
        .enrol(EnrolRequest { token: token.secret.clone(), csr_pem })
        .await
        .map_err(|status| anyhow::anyhow!("the gateway refused: {}", status.message()))?
        .into_inner();
    // The TLS check already pinned this authority; checking the copy we save keeps the two the same.
    if tls::sha256_hex(&tls::first_der(&response.ca_pem)?) != token.authority_sha256 {
        bail!("the gateway sent a different authority than the token names");
    }
    let enrolment = Enrolment { gateway, machine_id: response.machine_id, machine_name: response.machine_name };
    let identity = ClientIdentity { certificate_pem: response.certificate_pem, key_pem: key.serialize_pem() };
    state.save(&enrolment, &identity, &response.ca_pem).await?;
    Ok(enrolment)
}

fn hostname() -> String {
    sysinfo::System::host_name().unwrap_or_else(|_| "demand-agent".into())
}
