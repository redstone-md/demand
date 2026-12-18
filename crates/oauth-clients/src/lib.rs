//! OAuth clients built into Demand, so a self-hosted panel and `demand-restore` can connect a drive with no
//! setup at the provider. Both use the same client: Google Drive's `drive.file` scope reaches only files
//! written through the client's own project, so the recovery tool must sign in with the client the panel used.

/// An installed-app ("Desktop app") client. Providers treat its secret as non-confidential: it ships in every
/// copy of the app, PKCE protects the code, and the provider only redirects to loopback addresses.
pub struct DesktopClient {
    pub client_id: &'static str,
    pub client_secret: &'static str,
}

/// Demand's Google Drive client, of type Desktop app.
pub const GDRIVE: DesktopClient = DesktopClient {
    client_id: "846718271437-vif7b3ccn470s3m0fv5fa1eaht8kcinm.apps.googleusercontent.com",
    client_secret: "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",
};
