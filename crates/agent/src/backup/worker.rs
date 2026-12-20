//! The child process that runs one backup request. Stdin brings the request, then fresh drive tokens as
//! `BackupToken`s; stdout takes `BackupUpdate`s, the last of which is the result. Each message is a
//! big-endian `u32` length and the encoded message.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{BackupRequest, BackupToken, BackupUpdate, backup_repository};
use prost::Message;

use super::execute;

pub fn serve(servers: &Path, cache: &Path) -> Result<()> {
    lower_priority();
    let mut input = std::io::stdin().lock();
    let frame = read_frame(&mut input)?.context("cannot read the request")?;
    let request = BackupRequest::decode(frame.as_slice()).context("cannot decode the request")?;
    let token = SharedToken::new(drive_token(&request));
    let fresh = token.clone();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        while let Ok(Some(frame)) = read_frame(&mut input) {
            if let Ok(update) = BackupToken::decode(frame.as_slice()) {
                fresh.set(update.access_token);
            }
        }
    });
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
    let body = execute(&request, &servers.join(&request.server_id), cache, &token, emit.clone());
    emit(body);
    Ok(())
}

/// A frame is a request or a token; anything larger is a broken parent.
const MAX_FRAME: u32 = 1 << 20;

/// The next frame, or `None` at the end of the input.
fn read_frame(input: &mut impl Read) -> Result<Option<Vec<u8>>> {
    let mut size = [0; 4];
    if let Err(error) = input.read_exact(&mut size) {
        return if error.kind() == std::io::ErrorKind::UnexpectedEof { Ok(None) } else { Err(error.into()) };
    }
    let size = u32::from_be_bytes(size);
    anyhow::ensure!(size <= MAX_FRAME, "the agent sent a frame of {size} bytes");
    let mut frame = vec![0; size as usize];
    input.read_exact(&mut frame)?;
    Ok(Some(frame))
}

/// The access token the request starts with; empty for storage that is not a drive.
fn drive_token(request: &BackupRequest) -> String {
    match request.repository.as_ref().and_then(|repository| repository.location.as_ref()) {
        Some(backup_repository::Location::Oauth(drive)) => drive.access_token.clone(),
        _ => String::new(),
    }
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
