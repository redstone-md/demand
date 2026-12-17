//! `demand-agent`: enrols a machine with a Demand control plane and keeps it connected.
//!
//! It dials out to the gateway, so the machine needs no public address. It runs on a single thread to
//! stay within the resource budget of a 1 vCPU / 1 GB machine.

mod facts;
mod join;
mod processes;
mod servers;
mod session;
mod state;
mod tls;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

use state::StateDir;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Where the machine's key, certificate and enrolment live.
    #[arg(long, env = "DEMAND_AGENT_STATE", default_value = "/var/lib/demand-agent", global = true)]
    state_dir: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Enrol this machine with the command the console shows under Machines → Add machine.
    Join {
        /// The gateway address, such as https://demand.example:8443.
        gateway: String,
        /// The one-time token, dmd1_….
        token: String,
    },
    /// Connect to the gateway and stay connected.
    Run {
        /// Where game data goes; its disk is the one reported.
        #[arg(long, env = "DEMAND_AGENT_DATA", default_value = "/var/lib/demand-agent")]
        data_dir: PathBuf,
    },
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    // ring keeps the static binary small; post-quantum key exchange is not needed for this link yet.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cli = Cli::parse();
    let state = StateDir::new(cli.state_dir);
    let result = match cli.command {
        Command::Join { gateway, token } => join::join(&gateway, &token, &state).await.map(|enrolment| {
            session::log(&format!(
                "enrolled as {} ({}); start it with `demand-agent run`",
                enrolment.machine_name, enrolment.machine_id
            ));
        }),
        Command::Run { data_dir } => tokio::select! {
            result = session::run(&state, &data_dir) => result,
            _ = tokio::signal::ctrl_c() => Ok(()),
        },
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            session::log(&format!("{error:#}"));
            ExitCode::FAILURE
        }
    }
}
