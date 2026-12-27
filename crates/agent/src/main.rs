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
        /// The program to run games with where both are installed; without it Docker is taken first.
        #[arg(long, env = "DEMAND_AGENT_ENGINE")]
        engine: Option<servers::Engine>,
    },
    /// Prints the container programs this version can use, one a line; the installers ask before they install one.
    #[command(hide = true)]
    Runtimes,
    /// Runs one backup request from stdin; started by `run`.
    #[command(hide = true)]
    BackupWorker {
        #[arg(long)]
        servers: PathBuf,
        #[arg(long)]
        cache: PathBuf,
    },
}

fn main() -> ExitCode {
    // ring keeps the static binary small; post-quantum key exchange is not needed for this link yet.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let cli = Cli::parse();
    let result = match cli.command {
        // rustic's storage layer blocks on a runtime of its own, which cannot nest inside the agent's.
        Command::BackupWorker { servers, cache } => demand_agent::backup::worker::serve(&servers, &cache),
        Command::Runtimes => {
            println!("docker\npodman");
            Ok(())
        }
        command => match tokio::runtime::Builder::new_current_thread().enable_all().build() {
            Ok(runtime) => runtime.block_on(agent(command, StateDir::new(cli.state_dir))),
            Err(error) => Err(error.into()),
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

async fn agent(command: Command, state: StateDir) -> anyhow::Result<()> {
    match command {
        Command::Join { gateway, token } => join::join(&gateway, &token, &state).await.map(|enrolment| {
            session::log(&format!(
                "enrolled as {} ({}); start it with `demand-agent run`",
                enrolment.machine_name, enrolment.machine_id
            ));
        }),
        Command::Run { data_dir, engine } => tokio::select! {
            result = session::run(&state, &data_dir, engine) => result,
            _ = tokio::signal::ctrl_c() => Ok(()),
        },
        Command::BackupWorker { .. } | Command::Runtimes => Ok(()),
    }
}
