//! `demand-restore`: restores a Demand server's backups from its recovery kit and the owner's storage, for
//! when the Demand instance or its host is gone. See `crates/restore/README.md`.

mod access;
mod cli;
mod commands;
mod console;
mod kit;

use std::process::ExitCode;

use clap::Parser;

use cli::{Cli, Command};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Some(Command::List(source)) => commands::list(source),
        None => commands::restore(&cli.restore),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
