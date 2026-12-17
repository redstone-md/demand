//! TLS to the gateway. The agent trusts only the gateway's own authority: at enrolment it is the
//! certificate whose SHA-256 the token carries, later the CA saved then. The address dialled does not
//! matter; the server certificate must name [`GATEWAY_SERVER_NAME`].

use std::sync::Arc;

use anyhow::{Context, Result};
use demand_protocol::GATEWAY_SERVER_NAME;
use hyper_util::client::legacy::connect::HttpConnector;
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms, ring};
use rustls::{ClientConfig, DigitallySignedStruct, RootCertStore, SignatureScheme};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime};
use sha2::{Digest, Sha256};
use tonic::codegen::http::Uri;
use tonic::codegen::http::uri::Scheme;
use tonic::transport::{Channel, Endpoint};
use tower::{BoxError, Service};

/// Which authority the gateway's certificate must chain to.
#[derive(Clone, Debug)]
pub enum Trust {
    /// The CA whose DER has this SHA-256, sent by the gateway after its own certificate.
    Fingerprint(String),
    /// A CA certificate saved at enrolment, PEM.
    Authority(String),
}

/// The machine's certificate and key, PEM, for `Connect`.
pub struct ClientIdentity {
    pub certificate_pem: String,
    pub key_pem: String,
}

/// An HTTP/2 channel to the gateway at `url`.
pub async fn channel(url: &str, trust: Trust, identity: Option<&ClientIdentity>) -> Result<Channel> {
    #[allow(deprecated)]
    let provider = Arc::new(ring::default_provider());
    let verifier = Arc::new(Pinned { trust: resolve(trust, &provider)?, provider: provider.clone() });
    let builder = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()?
        .dangerous()
        .with_custom_certificate_verifier(verifier);
    let config = match identity {
        Some(identity) => {
            let chain = CertificateDer::pem_slice_iter(identity.certificate_pem.as_bytes())
                .collect::<Result<Vec<_>, _>>()
                .context("the machine certificate is not PEM")?;
            let key =
                PrivateKeyDer::from_pem_slice(identity.key_pem.as_bytes()).context("the machine key is not PEM")?;
            builder.with_client_auth_cert(chain, key)?
        }
        None => builder.with_no_client_auth(),
    };
    let mut http = HttpConnector::new();
    http.enforce_http(false);
    let connector = hyper_rustls::HttpsConnectorBuilder::new()
        .with_tls_config(config)
        .https_only()
        .enable_http2()
        .wrap_connector(http);
    // tonic built with its own TLS (cargo unifies features with the control plane's in a workspace
    // build) refuses an https endpoint it holds no TLS settings for, so it dials http and this
    // connector turns the address back to https before the handshake.
    anyhow::ensure!(url.starts_with("https://"), "the gateway address must start with https://");
    let target = with_scheme(url.parse().context("the gateway address is not a URL")?, Scheme::HTTP)
        .map_err(|error| anyhow::anyhow!("the gateway address is not a URL: {error}"))?;
    let dial = tower::service_fn(move |uri: Uri| {
        let mut https = connector.clone();
        async move { https.call(with_scheme(uri, Scheme::HTTPS)?).await }
    });
    Endpoint::from(target)
        .connect_with_connector(dial)
        .await
        .with_context(|| format!("cannot reach the gateway at {url}"))
}

fn with_scheme(uri: Uri, scheme: Scheme) -> Result<Uri, BoxError> {
    let mut parts = uri.into_parts();
    parts.scheme = Some(scheme);
    Ok(Uri::from_parts(parts)?)
}

/// SHA-256 of a certificate's DER, lowercase hex.
pub fn sha256_hex(der: &[u8]) -> String {
    hex::encode(Sha256::digest(der))
}

/// The first certificate of a PEM text, DER.
pub fn first_der(pem: &str) -> Result<CertificateDer<'static>> {
    CertificateDer::from_pem_slice(pem.as_bytes()).context("not a PEM certificate")
}

enum Resolved {
    Fingerprint(String),
    Authority(Arc<WebPkiServerVerifier>),
}

fn resolve(trust: Trust, provider: &Arc<CryptoProvider>) -> Result<Resolved> {
    Ok(match trust {
        Trust::Fingerprint(sha256) => Resolved::Fingerprint(sha256),
        Trust::Authority(pem) => Resolved::Authority(verifier(first_der(&pem)?, provider)?),
    })
}

fn verifier(root: CertificateDer<'static>, provider: &Arc<CryptoProvider>) -> Result<Arc<WebPkiServerVerifier>> {
    let mut roots = RootCertStore::empty();
    roots.add(root)?;
    Ok(WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone()).build()?)
}

struct Pinned {
    trust: Resolved,
    provider: Arc<CryptoProvider>,
}

impl std::fmt::Debug for Pinned {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pinned")
    }
}

impl Pinned {
    fn algorithms(&self) -> &WebPkiSupportedAlgorithms {
        &self.provider.signature_verification_algorithms
    }
}

impl ServerCertVerifier for Pinned {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let name =
            ServerName::try_from(GATEWAY_SERVER_NAME).map_err(|_| rustls::Error::General("server name".into()))?;
        let check = |verifier: &WebPkiServerVerifier| {
            verifier.verify_server_cert(end_entity, intermediates, &name, ocsp_response, now)
        };
        match &self.trust {
            Resolved::Authority(verifier) => check(verifier),
            Resolved::Fingerprint(sha256) => {
                let root = intermediates
                    .iter()
                    .find(|certificate| sha256_hex(certificate) == *sha256)
                    .ok_or_else(|| rustls::Error::General("the gateway's authority does not match the token".into()))?;
                let verifier = verifier(root.clone().into_owned(), &self.provider)
                    .map_err(|error| rustls::Error::General(error.to_string()))?;
                check(&verifier)
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(message, certificate, signature, self.algorithms())
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signature: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(message, certificate, signature, self.algorithms())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms().supported_schemes()
    }
}
