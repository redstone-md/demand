//! The gRPC endpoint agents dial: TLS with the instance's own authority, and a client certificate for
//! every call but `Enrol`. It runs as a background task beside the web server, on its own port.

mod files;
mod session;
mod settling;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::gateway_server::GatewayServer;
use tonic::transport::{Certificate, Identity, Server, ServerTlsConfig};
use voltrs::{AppHandle, Error, Result, log};

use crate::machines::Machines;
use crate::machines::application::MachineService;

/// Serves agents until the app stops. A failure is logged: the console keeps working without it.
pub async fn run(app: AppHandle) {
    let machines = app.state::<Machines>();
    if let Err(error) = serve(&app, machines.service.clone(), machines.port).await {
        log::error(&format!("agent gateway stopped: {}", error.message()));
    }
}

async fn serve(app: &AppHandle, service: Arc<MachineService>, port: u16) -> Result<()> {
    let authority = service.authority().await?;
    let identity = authority.server_identity()?;
    let tls = ServerTlsConfig::new()
        .identity(Identity::from_pem(identity.certificate_pem, identity.key_pem))
        .client_ca_root(Certificate::from_pem(authority.certificate_pem()))
        // Enrol comes before the machine has a certificate; Connect checks for one itself.
        .client_auth_optional(true);
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    log::info(&format!("agent gateway on {address}"));
    let shutdown = {
        let service = service.clone();
        async move {
            app.stopping().await;
            service.live().kick_all();
        }
    };
    Server::builder()
        .tls_config(tls)
        .map_err(|error| Error::internal(format!("gateway TLS: {error}")))?
        .http2_keepalive_interval(Some(Duration::from_secs(30)))
        .http2_keepalive_timeout(Some(Duration::from_secs(10)))
        .add_service(GatewayServer::new(session::Gateway::new(service)))
        .serve_with_shutdown(address, shutdown)
        .await
        .map_err(|error| Error::internal(format!("cannot serve on {address}: {error}")))
}
