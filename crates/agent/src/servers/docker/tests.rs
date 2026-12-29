//! Runs a real container through whichever engine this machine has; asked for with `--ignored`.

use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::time::Duration;

use demand_protocol::v1::{Installer, ServerSpec};
use futures_util::{FutureExt, StreamExt};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use super::DockerRuntime;

const IMAGE: &str = "busybox:1.36";
/// Each is sent over a connection of its own, which must not close before the line is through.
const LINES: usize = 50;
const PORT: u16 = 25998;
const ANSWER: &str = "echo reached | nc -l -p 25998 &";
const SCRIPT: &str = r#"trap "echo stopped; exit 7" INT; touch kept && echo "ready $(id -u)"
while read -r line; do echo "got $line"; done"#;

fn folder() -> PathBuf {
    let folder = std::env::temp_dir().join(format!("demand-engine-{}", std::process::id()));
    std::fs::create_dir_all(folder.join("data")).unwrap();
    std::os::unix::fs::chown(folder.join("data"), Some(988), Some(988)).unwrap();
    std::fs::write(folder.join("passwd"), "container:x:988:988::/home/container:/bin/sh\n").unwrap();
    std::fs::write(folder.join("install.sh"), "echo installed > /mnt/server/made; exit 3\n").unwrap();
    folder
}

#[tokio::test]
#[ignore = "needs root and Docker or Podman"]
async fn a_server_installs_talks_and_stops() {
    let runtime = DockerRuntime::connect(None).await.expect("neither Docker nor Podman answers");
    println!("engine: {:?}", runtime.engine());
    let folder = folder();
    let id = format!("test-{}", std::process::id());
    let spec =
        ServerSpec { id: id.clone(), image: IMAGE.into(), memory_mb: 128, port: PORT.into(), ..Default::default() };

    let installer = Installer { image: IMAGE.into(), entrypoint: "sh".into(), ..Default::default() };
    let (exit, output) =
        runtime.install(&spec, &installer, &folder.join("data"), &folder.join("install.sh")).await.unwrap();
    assert_eq!(exit.code, 3, "{output}");
    assert!(folder.join("data/made").exists());

    let played = AssertUnwindSafe(play(&runtime, &spec, &folder)).catch_unwind().await;
    runtime.discard(&id).await.unwrap();
    runtime.discard(&id).await.unwrap();
    std::fs::remove_dir_all(folder).unwrap();
    if let Err(failure) = played {
        std::panic::resume_unwind(failure);
    }
}

async fn play(runtime: &DockerRuntime, spec: &ServerSpec, folder: &Path) {
    let id = &spec.id;
    // The image has no entrypoint of Pterodactyl's, so its shell is given the script as the first line of input.
    runtime.start(spec, &folder.join("data"), &folder.join("passwd"), None).await.unwrap();
    assert!(runtime.running().await.unwrap().iter().any(|server| server.id == *id));
    runtime.address(id).await.unwrap();
    let mut console = Box::pin(runtime.console(id, true));
    let mut seen = String::new();
    runtime.send(id, &format!("{ANSWER} cd /home/container; {}", SCRIPT.replace('\n', "; "))).await.unwrap();
    for number in 0..LINES {
        runtime.send(id, &format!("line {number}")).await.unwrap();
    }
    let read = async {
        while seen.matches("got line").count() < LINES {
            seen.push_str(&console.next().await.expect("the console ended"));
        }
    };
    let all = tokio::time::timeout(Duration::from_secs(20), read).await;
    assert!(all.is_ok() && seen.contains("ready 988"), "{seen}");
    let mut answer = String::new();
    let visit = async { TcpStream::connect(("127.0.0.1", PORT)).await?.read_to_string(&mut answer).await };
    let visit = tokio::time::timeout(Duration::from_secs(5), visit).await;
    assert!(answer.contains("reached"), "the published port does not lead to the server: {visit:?}");
    runtime.signal(id, "SIGINT").await.unwrap();
    let exit = tokio::time::timeout(Duration::from_secs(20), runtime.exited(id)).await.unwrap().unwrap();
    assert_eq!(exit.code, 7);
    let ending = runtime.ending(id).await;
    assert!(!ending.oom_killed && ending.uptime_seconds < 60, "{ending:?}");
}
