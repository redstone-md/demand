//! The gateway's certificate authority: it signs the gateway's server certificate and one client
//! certificate per machine. Agents pin it at enrolment, so it needs no public CA or domain name.

use demand_protocol::{GATEWAY_SERVER_NAME, bridge_server_name};
use rcgen::{
    BasicConstraints, CertificateParams, CertificateSigningRequestParams, DnType, ExtendedKeyUsagePurpose, IsCa,
    Issuer, KeyPair, KeyUsagePurpose,
};
use rustls_pki_types::pem::PemObject;
use sha2::{Digest, Sha256};
use time::{Duration, OffsetDateTime};
use voltrs::{Error, Result};

use crate::machines::domain::{AuthorityRepository, StoredAuthority};

const AUTHORITY_YEARS: i64 = 20;
/// Machine certificates outlive any reinstall plan; removing the machine revokes its certificate.
const MACHINE_YEARS: i64 = 10;
/// The server certificate is issued again at every start.
const SERVER_DAYS: i64 = 365;

/// A certificate and its private key, PEM.
pub struct Identity {
    pub certificate_pem: String,
    pub key_pem: String,
}

pub struct Authority {
    issuer: Issuer<'static, KeyPair>,
    certificate_pem: String,
    sha256: String,
}

impl Authority {
    /// The stored authority, or a new one stored on first start.
    pub async fn load_or_create(store: &dyn AuthorityRepository) -> Result<Self> {
        let stored = match store.load().await? {
            Some(stored) => stored,
            None => store.init(&generate()?).await?,
        };
        Self::from_stored(&stored)
    }

    fn from_stored(stored: &StoredAuthority) -> Result<Self> {
        let key = KeyPair::from_pem(&stored.key_pem).map_err(failed)?;
        let issuer = Issuer::from_ca_cert_pem(&stored.certificate_pem, key).map_err(failed)?;
        let der = pem_der(&stored.certificate_pem)?;
        Ok(Self { issuer, certificate_pem: stored.certificate_pem.clone(), sha256: sha256_hex(&der) })
    }

    pub fn certificate_pem(&self) -> &str {
        &self.certificate_pem
    }

    /// SHA-256 of the CA certificate, which enrolment tokens carry.
    pub fn sha256(&self) -> &str {
        &self.sha256
    }

    /// A fresh server certificate for [`GATEWAY_SERVER_NAME`], with the CA after it in the chain.
    pub fn server_identity(&self) -> Result<Identity> {
        let key = KeyPair::generate().map_err(failed)?;
        let mut params = CertificateParams::new(vec![GATEWAY_SERVER_NAME.to_owned()]).map_err(failed)?;
        params.distinguished_name.push(DnType::CommonName, GATEWAY_SERVER_NAME);
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        validity(&mut params, Duration::days(SERVER_DAYS));
        let certificate = params.signed_by(&key, &self.issuer).map_err(failed)?;
        Ok(Identity {
            certificate_pem: format!("{}{}", certificate.pem(), self.certificate_pem),
            key_pem: key.serialize_pem(),
        })
    }

    /// A fresh server certificate for the tunnel listener of bridge machine `id`. Game hosts check its
    /// name, so a certificate of one bridge cannot stand in for another.
    pub fn bridge_identity(&self, id: &str) -> Result<Identity> {
        let name = bridge_server_name(id);
        let key = KeyPair::generate().map_err(failed)?;
        let mut params = CertificateParams::new(vec![name.clone()]).map_err(failed)?;
        params.distinguished_name.push(DnType::CommonName, name);
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ServerAuth];
        validity(&mut params, Duration::days(SERVER_DAYS));
        let certificate = params.signed_by(&key, &self.issuer).map_err(failed)?;
        Ok(Identity {
            certificate_pem: format!("{}{}", certificate.pem(), self.certificate_pem),
            key_pem: key.serialize_pem(),
        })
    }

    /// Signs the key of a certificate request for machine `id`; the request's own names are ignored.
    /// Returns the certificate, PEM, and its SHA-256.
    pub fn sign_machine(&self, csr_pem: &str, id: &str) -> Result<(String, String)> {
        let request = CertificateSigningRequestParams::from_pem(csr_pem)
            .map_err(|_| Error::bad_request("the certificate request is not valid"))?;
        let mut params = CertificateParams::new(Vec::<String>::new()).map_err(failed)?;
        params.distinguished_name.push(DnType::CommonName, id);
        params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
        validity(&mut params, Duration::days(365 * MACHINE_YEARS));
        let certificate = params.signed_by(&request.public_key, &self.issuer).map_err(failed)?;
        Ok((certificate.pem(), sha256_hex(certificate.der())))
    }
}

/// SHA-256 of a certificate's DER, lowercase hex.
pub fn sha256_hex(der: &[u8]) -> String {
    hex::encode(Sha256::digest(der))
}

fn generate() -> Result<StoredAuthority> {
    let key = KeyPair::generate().map_err(failed)?;
    let mut params = CertificateParams::new(Vec::<String>::new()).map_err(failed)?;
    params.distinguished_name.push(DnType::CommonName, "Demand gateway authority");
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    validity(&mut params, Duration::days(365 * AUTHORITY_YEARS));
    let certificate = params.self_signed(&key).map_err(failed)?;
    Ok(StoredAuthority { certificate_pem: certificate.pem(), key_pem: key.serialize_pem() })
}

/// From an hour ago, so a machine whose clock runs a little behind still accepts the certificate.
fn validity(params: &mut CertificateParams, length: Duration) {
    let now = OffsetDateTime::now_utc();
    params.not_before = now - Duration::hours(1);
    params.not_after = now + length;
}

fn pem_der(pem: &str) -> Result<Vec<u8>> {
    rustls_pki_types::CertificateDer::from_pem_slice(pem.as_bytes())
        .map(|der| der.to_vec())
        .map_err(|_| Error::internal("the gateway authority is not a PEM certificate"))
}

fn failed(error: rcgen::Error) -> Error {
    Error::internal(format!("certificate: {error}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rustls::RootCertStore;
    use rustls::server::WebPkiClientVerifier;
    use rustls_pki_types::{CertificateDer, UnixTime};

    use super::*;

    #[test]
    fn a_machine_certificate_passes_the_gateways_client_check() {
        let authority = Authority::from_stored(&generate().unwrap()).unwrap();
        let key = KeyPair::generate().unwrap();
        let request = CertificateParams::new(vec!["gateway.example".to_owned()]).unwrap();
        let csr = request.serialize_request(&key).unwrap().pem().unwrap();

        let (pem, sha256) = authority.sign_machine(&csr, "machine-1").unwrap();
        let certificate = CertificateDer::from_pem_slice(pem.as_bytes()).unwrap();
        assert_eq!(sha256_hex(&certificate), sha256);

        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from_pem_slice(authority.certificate_pem().as_bytes()).unwrap()).unwrap();
        #[allow(deprecated)]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider).build().unwrap();
        verifier.verify_client_cert(&certificate, &[], UnixTime::now()).unwrap();
        // The request asked for a server name; the authority must not grant one.
        assert!(!String::from_utf8_lossy(&certificate).contains("gateway.example"));
    }
}
