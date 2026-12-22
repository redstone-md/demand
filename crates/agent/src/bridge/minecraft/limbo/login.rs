//! Waiting on the login screen: the client is asked a question of a plugin it does not have every few seconds,
//! which it answers and which keeps it from giving up. No mod or version minds, since the login itself has not
//! begun; the server gets it from the start.

use std::io;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::{Outcome, Wait, words};
use crate::bridge::Context;
use crate::bridge::minecraft::packets::{self, packet, string};
use crate::bridge::minecraft::{Handshake, timed};
use crate::bridge::route::Peers;

/// A client gives up after 30 seconds of silence.
const ASK_EVERY: Duration = Duration::from_secs(10);
/// How long a client may take to answer; a modded one can be slow.
const ANSWER: Duration = Duration::from_secs(30);
const QUESTION: i32 = 4;
const DISCONNECT: i32 = 0;

pub async fn keep(mut player: TcpStream, hello: Handshake, mut wait: Wait, context: &Context) -> io::Result<()> {
    let peers = Peers { player: player.peer_addr()?, bridge: player.local_addr()? };
    let (id, start) = timed(packets::read_packet(&mut player)).await?;
    if id != 0 {
        return Err(packets::invalid("expected the start of a login"));
    }
    let mut asked = 0;
    loop {
        match wait.outcome() {
            Outcome::Runs => break,
            Outcome::Failed => {
                let reason = words::failed(wait.route().language).to_string();
                return goodbye(player, &reason).await;
            }
            Outcome::Waiting => {}
        }
        let mut question = Vec::new();
        packets::write_varint(asked, &mut question);
        question.extend(string("demand:wait"));
        player.write_all(&packet(QUESTION, &question)).await?;
        asked += 1;
        // The answer is read before anything else, so the server never sees one it did not ask for.
        tokio::time::timeout(ANSWER, packets::read_packet(&mut player)).await??;
        tokio::select! {
            () = settle(&mut wait) => {}
            _ = player.read_u8() => return Ok(()),
        }
    }
    let mut game = match wait.dial(context, Some(peers)).await {
        Ok(game) => game,
        Err(error) => {
            context.note_unreachable(&wait.route().server_id, &error);
            return goodbye(player, &words::failed(wait.route().language).to_string()).await;
        }
    };
    game.write_all(&hello.framed(context.limbo.returns(&peers, &hello))).await?;
    game.write_all(&packet(0, &start)).await?;
    tokio::io::copy_bidirectional(&mut player, &mut game).await.map(|_| ())
}

/// Waits until the server runs or it is time to ask again.
async fn settle(wait: &mut Wait) {
    let _ = tokio::time::timeout(ASK_EVERY, async {
        while wait.outcome() == Outcome::Waiting {
            wait.news(ASK_EVERY).await;
        }
    })
    .await;
}

/// The message players got before there was a limbo.
pub async fn turn_away(player: TcpStream, wait: &Wait) -> io::Result<()> {
    let reason = serde_json::json!({ "text": "", "extra": wait.route().notice().disconnect() });
    goodbye(player, &reason.to_string()).await
}

async fn goodbye(mut player: TcpStream, reason: &str) -> io::Result<()> {
    player.write_all(&packet(DISCONNECT, &string(reason))).await?;
    player.shutdown().await
}
