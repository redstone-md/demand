//! `list`: every server of the kit, or the one named, with its snapshots.

use anyhow::Result;

use super::Recovery;
use crate::cli::Source;
use crate::console::{Prompter, snapshot_table};

pub fn list(source: &Source) -> Result<()> {
    let recovery = Recovery::connect(source, Prompter::detect())?;
    let servers = match &source.server {
        Some(wanted) => vec![recovery.kit.find(wanted)?],
        None => recovery.kit.servers.iter().collect(),
    };
    for server in servers {
        let snapshots = recovery.store(server)?.snapshots()?;
        print!("{}\n{}", server.label(), snapshot_table(&snapshots));
    }
    Ok(())
}
