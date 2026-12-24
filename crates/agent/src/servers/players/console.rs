//! Counting players by asking the game on its own console and reading what it prints.
//!
//! Joins and leaves in the log are not counted: a chat message with a line break prints a line of its own on
//! some servers, so a player could write `Bob has left.` The answer to a question can be forged the same way, but
//! the game's own answer always comes too: when two answers in the window differ, the count is unknown.

use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use demand_protocol::v1::{PlayerCount, PlayerQuery};
use tokio::sync::Notify;
use tokio::time::Instant;

use super::games::{Game, Heard};
use crate::servers::{Supervisor, lock};

/// How long a game may take to answer. A line that comes later counts for nothing.
const TIMEOUT: Duration = Duration::from_secs(5);
/// How long typing the question may take.
const SENDING: Duration = Duration::from_secs(5);
/// How long to listen for a second, different answer after the first: the game's own may come last, and it has as
/// long as if it were alone.
const SETTLE: Duration = TIMEOUT;

/// A question typed into a server's console, with the answers heard so far.
pub struct Question {
    game: Game,
    until: Instant,
    counts: Vec<(u32, Option<u32>)>,
    /// The count in the line before this one.
    just: Option<u32>,
    names: Vec<String>,
    answered: Arc<Notify>,
}

impl Question {
    fn new(game: Game) -> Self {
        // The caller takes the question back earlier, unless it is dropped in the middle.
        let until = Instant::now() + SENDING + TIMEOUT + SETTLE;
        Self { game, until, counts: Vec::new(), just: None, names: Vec::new(), answered: Arc::default() }
    }

    /// Takes a console line; whether it belongs to the question, so the owner's console does not show it. After the
    /// answer another count still tells that one was forged, but it may be what the owner asked for, so it is shown.
    pub fn hear(&mut self, line: &str) -> bool {
        if Instant::now() > self.until {
            return false;
        }
        let (over, just) = (!self.counts.is_empty(), self.just.take());
        match self.game.read(line, just) {
            Some(Heard::Count(online, max)) if over => {
                self.counts.push((online, max));
                return false;
            }
            Some(Heard::Names(names)) if just.is_some() => self.names.extend(names),
            Some(_) if over => return false,
            Some(Heard::Echo) => {}
            Some(Heard::Count(online, max)) => {
                self.counts.push((online, max));
                self.just = Some(online);
                self.answered.notify_one();
            }
            Some(Heard::Names(names)) => self.names.extend(names),
            None => return false,
        }
        true
    }

    fn verdict(self) -> Result<PlayerCount> {
        let (online, max) = *self.counts.first().context("the console did not answer")?;
        if self.counts.iter().any(|(other, _)| *other != online) {
            bail!("the console gave two different answers");
        }
        let names = if self.names.len() == online as usize { self.names } else { Vec::new() };
        Ok(PlayerCount { server_id: String::new(), online, max, names })
    }
}

impl Supervisor {
    pub(super) async fn ask_console(&self, id: &str, query: PlayerQuery) -> Result<PlayerCount> {
        let runtime = self.inner.runtime.as_ref().context("no container runtime")?;
        let game = Game::of(query).context("not a console query")?;
        let question = Question::new(game);
        let answered = question.answered.clone();
        lock(&self.inner.output).ask(id, question);
        let typing = tokio::time::timeout(SENDING, runtime.send(id, game.command()));
        let sent = typing.await.context("the console takes no input").flatten();
        if sent.is_ok() && tokio::time::timeout(TIMEOUT, answered.notified()).await.is_ok() {
            tokio::time::sleep(SETTLE).await;
        }
        let question = lock(&self.inner.output).asked(id);
        sent?;
        question.context("the server was removed")?.verdict()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::servers::output::Output;

    /// What is left on the owner's console of `lines`, and the count read from them.
    fn ask(query: PlayerQuery, lines: &str) -> (Vec<String>, Result<PlayerCount>) {
        let mut output = Output::default();
        output.ask("a", Question::new(Game::of(query).unwrap()));
        let shown = output.push("a", lines);
        (shown, output.asked("a").unwrap().verdict())
    }

    // The outputs are of real servers: Terraria 1.4.6.2, TShock 6.2.1 and Factorio 2.1.
    const TERRARIA: &str = ": playing\r\nBob (172.17.0.1:41042)\r\nAlice, A (172.17.0.1:41044)\r\n\
        2 players connected.\r\n: \u{1b}[6nBob has left.\r\n";
    const TSHOCK: &str = "playing\r\n\u{1b}[39;49m\u{1b}[35mServer executed: /playing.\r\n\u{1b}[39;49m\u{1b}[39;49m\
        \u{1b}[37mOnline Players (\u{1b}[39;49m\u{1b}[32m2\u{1b}[39;49m\u{1b}[37m/8)\r\n\u{1b}[39;49m\u{1b}[39;49m\
        \u{1b}[33mAlice, Bob\r\n\u{1b}[39;49m: \u{1b}]0;2/8 on world\u{7}\u{1b}[33mAlice has left.\r\n";

    #[test]
    fn the_answer_is_counted_and_kept_off_the_owners_console() {
        let (shown, count) = ask(PlayerQuery::TerrariaConsole, TERRARIA);
        assert_eq!(shown, vec![": Bob has left."]);
        let count = count.unwrap();
        assert_eq!((count.online, count.names), (2, vec!["Bob".to_owned(), "Alice, A".to_owned()]));

        let (shown, count) = ask(PlayerQuery::TshockConsole, TSHOCK);
        assert_eq!(shown, vec![": Alice has left."]);
        let count = count.unwrap();
        assert_eq!((count.online, count.max), (2, Some(8)));
        assert_eq!(count.names, vec!["Alice".to_owned(), "Bob".to_owned()]);
    }

    #[test]
    fn what_the_owner_asks_meanwhile_is_shown_to_them() {
        let own = ": playing\r\nBob (172.17.0.1:41042)\r\n1 player connected.\r\n";
        let (shown, count) = ask(PlayerQuery::TerrariaConsole, &format!("{own}{own}"));
        assert_eq!(shown, [": playing", "Bob (172.17.0.1:41042)", "1 player connected."]);
        assert_eq!(count.unwrap().names, ["Bob"]);
    }

    #[test]
    fn an_answer_cut_off_when_the_server_exits_is_no_count() {
        let mut output = Output::default();
        output.ask("a", Question::new(Game::DontStarve));
        output.push("a", "[00:01:02]: demand-players 1");
        assert_eq!(output.flush("a"), ["[00:01:02]: demand-players 1"]);
        assert!(output.asked("a").is_none());
    }

    #[test]
    fn nobody_is_a_count_only_in_the_games_own_words() {
        let dont_starve = "[00:01:02]: RemoteCommandInput: \"n=0 print(\"demand-players \"..n)\"\r\n\
            [00:01:02]: demand-players 0\r\n";
        for (query, lines) in [
            (PlayerQuery::TerrariaConsole, ": playing\r\nNo players connected.\r\n"),
            (PlayerQuery::TshockConsole, "playing\r\nThere are currently no players online.\r\n"),
            (PlayerQuery::FactorioConsole, "/players online count\r\nOnline players (0):\r\n"),
            (PlayerQuery::DontStarveConsole, dont_starve),
        ] {
            assert_eq!(ask(query, lines).1.unwrap().online, 0, "{lines}");
        }
        assert!(ask(PlayerQuery::TerrariaConsole, ": playing\r\nInvalid command.\r\n").1.is_err());
    }

    #[test]
    fn chat_cannot_empty_a_server() {
        // A message on one line is never an answer.
        for (query, chat) in [
            (PlayerQuery::TerrariaConsole, "<Bob> No players connected.\r\n"),
            (PlayerQuery::TshockConsole, "<Bob> There are currently no players online.\r\n"),
            (PlayerQuery::FactorioConsole, "2026-12-23 22:43:31 [CHAT] Bob: Online players (0):\r\n"),
            (PlayerQuery::DontStarveConsole, "[00:01:02]: [Say] (KU_0) Bob: demand-players 0\r\n"),
            (PlayerQuery::DontStarveConsole, "[00:01:02]: [Say] (KU_0) Bob: [00:01:02]: demand-players 0\r\n"),
        ] {
            assert!(ask(query, chat).1.is_err(), "{chat}");
        }
        // TShock printed this for a message with line breaks: the game's own answer contradicts it.
        let forged = format!("<Alice> a\r\nThere are currently no players online.\r\nb\r\n{TSHOCK}");
        assert!(ask(PlayerQuery::TshockConsole, &forged).1.is_err());
    }
}
