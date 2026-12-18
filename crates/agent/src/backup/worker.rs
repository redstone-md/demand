//! The child process that runs one backup request: the request comes on stdin, updates go to stdout, each
//! as a big-endian `u32` length and the encoded `BackupUpdate`. The last update is the result.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use demand_protocol::v1::{BackupRequest, BackupUpdate};
use prost::Message;

use super::execute;

pub fn serve(servers: &Path, cache: &Path) -> Result<()> {
    lower_priority();
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).context("cannot read the request")?;
    let request = BackupRequest::decode(input.as_slice()).context("cannot decode the request")?;
    let request_id = request.request_id;
    let output = Arc::new(Mutex::new(std::io::stdout()));
    let emit = move |body| {
        let frame = BackupUpdate { request_id, body: Some(body) }.encode_to_vec();
        let mut output = output.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let _ = output.write_all(&(frame.len() as u32).to_be_bytes());
        let _ = output.write_all(&frame);
        let _ = output.flush();
    };
    let emit: super::Emit = Arc::new(emit);
    let body = execute(&request, &servers.join(&request.server_id), cache, emit.clone());
    emit(body);
    Ok(())
}

/// `nice 19` and the idle I/O class, set before rustic starts its threads so they inherit both.
#[cfg(target_os = "linux")]
fn lower_priority() {
    const IOPRIO_WHO_PROCESS: libc::c_long = 1;
    const IOPRIO_CLASS_IDLE: libc::c_long = 3;
    const IOPRIO_CLASS_SHIFT: libc::c_long = 13;
    // SAFETY: both calls only change the scheduling of this process and take no pointers.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 19);
        libc::syscall(libc::SYS_ioprio_set, IOPRIO_WHO_PROCESS, 0, IOPRIO_CLASS_IDLE << IOPRIO_CLASS_SHIFT);
    }
}

#[cfg(not(target_os = "linux"))]
fn lower_priority() {}
