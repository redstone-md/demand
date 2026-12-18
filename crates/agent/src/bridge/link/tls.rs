//! TLS for links between game machines and bridges, on the PKI agents already have: the gateway authority
//! signed every machine's client certificate, and control has it sign a server certificate for each bridge.
//! Both ends trust only that authority, so a link needs no public CA and no open port on the game machine.

use std::sync::Arc;

use anyhow::{Context, Result};
use rustls::crypto::{CryptoProvider, ring};
use rustls::server::WebPkiClientVerifier;
use rustls::{ClientConfig, RootCertStore, ServerConfig};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use sha2::{Digest, Sha256};
use tokio_rustls::{TlsAcceptor, TlsConnector};

/// This machine's certificate and key from enrolment, and the gateway authority, all PEM.
#[derive(Clone)]
pub struct Credentials {
    pub ca_pem: String,
    pub certificate_pem: String,
    pub key_pem: String,
}

fn provider() -> Arc<CryptoProvider> {
    #[allow(deprecated)]
    Arc::new(ring::default_provider())
}

fn roots(ca_pem: &str) -> Result<Arc<RootCertStore>> {
    let mut roots = RootCertStore::empty();
    for certificate in CertificateDer::pem_slice_iter(ca_pem.as_bytes()) {
        roots.add(certificate.context("the gateway authority is not PEM")?)?;
    }
    Ok(Arc::new(roots))
}

fn chain(pem: &str) -> Result<Vec<CertificateDer<'static>>> {
    CertificateDer::pem_slice_iter(pem.as_bytes()).collect::<Result<Vec<_>, _>>().context("a certificate is not PEM")
}

fn key(pem: &str) -> Result<PrivateKeyDer<'static>> {
    PrivateKeyDer::from_pem_slice(pem.as_bytes()).context("a private key is not PEM")
}

/// The bridge's side: its tunnel certificate, and a client certificate from the same authority required.
pub fn acceptor(certificate_pem: &str, key_pem: &str, ca_pem: &str) -> Result<TlsAcceptor> {
    let provider = provider();
    let verifier = WebPkiClientVerifier::builder_with_provider(roots(ca_pem)?, provider.clone()).build()?;
    let config = ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .with_client_cert_verifier(verifier)
        .with_single_cert(chain(certificate_pem)?, key(key_pem)?)?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

/// The game host's side: its machine certificate, and only the authority trusted for the bridge's.
pub fn connector(credentials: &Credentials) -> Result<TlsConnector> {
    let config = ClientConfig::builder_with_provider(provider())
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots(&credentials.ca_pem)?)
        .with_client_auth_cert(chain(&credentials.certificate_pem)?, key(&credentials.key_pem)?)?;
    Ok(TlsConnector::from(Arc::new(config)))
}

/// SHA-256 of a certificate's DER, lowercase hex, as control stores machine certificates.
pub fn sha256_hex(der: &[u8]) -> String {
    hex::encode(Sha256::digest(der))
}
