//! Command-line flags. Every prompt has a flag or variable, so the tool also runs unattended.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "demand-restore",
    version,
    about = "Restores a Demand server's backups from its recovery kit, without Demand.",
    args_conflicts_with_subcommands = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
    #[command(flatten)]
    pub restore: RestoreArgs,
}

#[derive(Subcommand)]
pub enum Command {
    /// Lists the kit's servers and their snapshots.
    List(Source),
}

#[derive(Args)]
pub struct RestoreArgs {
    #[command(flatten)]
    pub source: Source,
    /// `latest`, a snapshot id or its unique prefix.
    #[arg(long, value_name = "latest|ID")]
    pub snapshot: Option<String>,
    /// An empty or new folder to restore into.
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
}

/// Which kit and server, and how to reach the storage.
#[derive(Args)]
pub struct Source {
    /// The recovery kit JSON downloaded from Demand.
    #[arg(long, value_name = "FILE", env = "DEMAND_RESTORE_KIT")]
    pub kit: Option<PathBuf>,
    /// A server id or name from the kit.
    #[arg(long, value_name = "ID|NAME")]
    pub server: Option<String>,
    #[command(flatten)]
    pub credentials: Credentials,
}

/// Storage credentials. They stay in memory; prefer the variables or the prompts to flags, which other users
/// of the machine can see in the process list.
#[derive(Args, Default)]
pub struct Credentials {
    /// S3 or Demand storage access key id.
    #[arg(long, env = "DEMAND_RESTORE_ACCESS_KEY_ID", hide_env_values = true)]
    pub access_key_id: Option<String>,
    /// S3 or Demand storage secret access key.
    #[arg(long, env = "DEMAND_RESTORE_SECRET_ACCESS_KEY", hide_env_values = true)]
    pub secret_access_key: Option<String>,
    /// S3 session token, for temporary keys.
    #[arg(long, env = "DEMAND_RESTORE_SESSION_TOKEN", hide_env_values = true)]
    pub session_token: Option<String>,
    /// The folder that holds the repositories, when a local backup folder now lives elsewhere.
    #[arg(long, value_name = "DIR")]
    pub local_root: Option<String>,
    /// OAuth client id of the drive's desktop app; defaults to `DEMAND_RESTORE_<DRIVE>_CLIENT_ID`, then to the
    /// client built into Demand (Google Drive only).
    #[arg(long)]
    pub client_id: Option<String>,
    /// OAuth client secret, when the provider issues one; defaults to `DEMAND_RESTORE_<DRIVE>_CLIENT_SECRET`.
    #[arg(long, hide_env_values = true)]
    pub client_secret: Option<String>,
    /// A drive access token obtained elsewhere; skips the browser sign-in.
    #[arg(long, env = "DEMAND_RESTORE_ACCESS_TOKEN", hide_env_values = true)]
    pub access_token: Option<String>,
    /// Port of the sign-in callback on 127.0.0.1; 0 picks a free one. Set it for providers that match the
    /// registered redirect URI exactly.
    #[arg(long, default_value_t = 0)]
    pub redirect_port: u16,
}
