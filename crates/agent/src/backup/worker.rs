//! The child process that runs one backup request. Stdin brings the request, then fresh drive tokens as
//! `BackupToken`s; stdout takes `BackupUpdate`s, the last of which is the result. Each message is a
//! big-endian `u32` length and the encoded message.

use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use demand_backup_core::SharedToken;
use demand_protocol::v1::{BackupRequest, BackupToken, BackupUpdate, backup_repository, backup_request};
use prost::Message;

use super::execute;

pub fn serve(servers: &Path, cache: &Path) -> Result<()> {
    lower_priority();
    // One thread owns stdin for the whole job: the main thread must not hold its lock while the job runs,
    // or fresh tokens would wait behind it.
    let token = SharedToken::default();
    let (requests, request) = std::sync::mpsc::sync_channel(1);
    let fresh = token.clone();
    std::thread::spawn(move || listen(&mut std::io::stdin().lock(), &requests, &fresh));
    let request = request.recv().context("cannot read the request")??;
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

/// Reads the request, starts `token` with its drive token and hands the request over, then keeps `token`
/// at the newest `BackupToken` until the input ends.
fn listen(input: &mut impl Read, requests: &std::sync::mpsc::SyncSender<Result<BackupRequest>>, token: &SharedToken) {
    let request = read_frame(input).and_then(|frame| {
        let frame = frame.context("the input ended before the request")?;
        BackupRequest::decode(frame.as_slice()).context("cannot decode the request")
    });
    if let Ok(request) = &request {
        token.set(drive_token(request));
    }
    let abandonable = matches!(&request, Ok(BackupRequest { op: Some(backup_request::Op::CheckSnapshot(_)), .. }));
    if requests.send(request).is_err() {
        return;
    }
    while let Ok(Some(frame)) = read_frame(input) {
        if let Ok(update) = BackupToken::decode(frame.as_slice()) {
            token.set(update.access_token);
        }
    }
    // The agent keeps the input open while it lives. A check has nobody to report to after that, and must not
    // go on beside a server the next agent starts; that agent deletes the folder.
    if abandonable {
        std::process::exit(1);
    }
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

#[cfg(test)]
mod tests {
    use demand_protocol::v1::{BackupRepository, OAuthLocation};

    use super::*;

    fn frame(message: &impl Message) -> Vec<u8> {
        let body = message.encode_to_vec();
        [(body.len() as u32).to_be_bytes().to_vec(), body].concat()
    }

    #[test]
    fn hands_over_the_request_then_follows_tokens() {
        let drive = OAuthLocation { service: "gdrive".into(), root: "demand/s1".into(), access_token: "first".into() };
        let repository =
            BackupRepository { password: "pw".into(), location: Some(backup_repository::Location::Oauth(drive)) };
        let request = BackupRequest { request_id: 3, repository: Some(repository), ..BackupRequest::default() };
        let renewal = BackupToken { request_id: 3, access_token: "second".into() };
        let mut input = std::io::Cursor::new([frame(&request), frame(&renewal)].concat());
        let (requests, received) = std::sync::mpsc::sync_channel(1);
        let token = SharedToken::default();
        listen(&mut input, &requests, &token);
        assert_eq!(received.recv().unwrap().unwrap().request_id, 3);
        assert_eq!(token.get(), "second");
    }
}
