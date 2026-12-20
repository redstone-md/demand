//! The backup worker process: the request and then a drive token come framed on stdin, updates framed on
//! stdout. A token for a local repository is read and ignored, and the worker still answers.

use std::io::{Read, Write};
use std::process::{Command, Stdio};

use demand_protocol::v1::{
    BackupRepository, BackupRequest, BackupToken, BackupUpdate, ListSnapshots, LocalLocation, backup_repository,
    backup_request, backup_update,
};
use prost::Message;

fn frame(message: &impl Message) -> Vec<u8> {
    let body = message.encode_to_vec();
    let mut frame = (body.len() as u32).to_be_bytes().to_vec();
    frame.extend(body);
    frame
}

#[test]
fn reads_the_request_then_tokens_and_answers() {
    let root = std::env::temp_dir().join(format!("demand-worker-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("servers/server")).unwrap();
    let request = BackupRequest {
        request_id: 7,
        server_id: "server".into(),
        repository: Some(BackupRepository {
            password: "correct horse".into(),
            location: Some(backup_repository::Location::Local(LocalLocation {
                path: root.join("repo").display().to_string(),
            })),
        }),
        op: Some(backup_request::Op::List(ListSnapshots {})),
    };
    let mut worker = Command::new(env!("CARGO_BIN_EXE_demand-agent"))
        .arg("backup-worker")
        .arg("--servers")
        .arg(root.join("servers"))
        .arg("--cache")
        .arg(root.join("cache"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = worker.stdin.take().unwrap();
    input.write_all(&frame(&request)).unwrap();
    input.write_all(&frame(&BackupToken { request_id: 7, access_token: "fresh".into() })).unwrap();
    drop(input);

    let mut output = Vec::new();
    worker.stdout.take().unwrap().read_to_end(&mut output).unwrap();
    assert!(worker.wait().unwrap().success());
    let mut rest = output.as_slice();
    let mut last = None;
    while rest.len() >= 4 {
        let size = u32::from_be_bytes(rest[..4].try_into().unwrap()) as usize;
        last = Some(BackupUpdate::decode(&rest[4..4 + size]).unwrap());
        rest = &rest[4 + size..];
    }
    let last = last.expect("the worker answered");
    assert_eq!(last.request_id, 7);
    assert!(matches!(last.body, Some(backup_update::Body::Snapshots(_))), "got {:?}", last.body);
    let _ = std::fs::remove_dir_all(&root);
}
