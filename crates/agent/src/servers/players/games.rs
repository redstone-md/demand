//! The games asked on their console: what to type, and which lines are the answer.

use std::net::SocketAddr;

use demand_protocol::v1::PlayerQuery;

/// Prints the marker and the players of all shards. The game's own count (`shard_players`) knows those in the
/// caves but not those still choosing a character, whom only the client table lists, with the server itself as the
/// entry that has a `performance`.
const DONT_STARVE: &str = concat!(
    "if TheWorld and TheWorld.shard then local n=0 ",
    "for _,v in ipairs(TheNet:GetClientTable() or {}) do if v.performance==nil then n=n+1 end end ",
    "print(\"demand-players \"..math.max(n,TheWorld.shard.components.shard_players:GetNumPlayers())) end"
);
const DONT_STARVE_ANSWER: &str = "demand-players ";
/// The longest name Terraria allows.
const MAX_NAME: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Game {
    Factorio,
    /// Also tModLoader, which leaves the command as it is. English only.
    Terraria,
    Tshock,
    DontStarve,
}

/// What a console line says about the question.
pub enum Heard {
    /// The question itself, printed back.
    Echo,
    /// Players online, and the limit if the game says it.
    Count(u32, Option<u32>),
    Names(Vec<String>),
}

impl Game {
    pub fn of(query: PlayerQuery) -> Option<Self> {
        match query {
            PlayerQuery::FactorioConsole => Some(Self::Factorio),
            PlayerQuery::TerrariaConsole => Some(Self::Terraria),
            PlayerQuery::TshockConsole => Some(Self::Tshock),
            PlayerQuery::DontStarveConsole => Some(Self::DontStarve),
            _ => None,
        }
    }

    pub fn command(self) -> &'static str {
        match self {
            // Not a script command, so it neither asks for a confirmation nor turns achievements off.
            Self::Factorio => "/players online count",
            Self::Terraria | Self::Tshock => "playing",
            Self::DontStarve => DONT_STARVE,
        }
    }

    /// Reads a whole line; one that only contains an answer, as chat does, is none. `counted` is the count
    /// in the line just before, which the names follow in TShock.
    pub fn read(self, line: &str, counted: Option<u32>) -> Option<Heard> {
        // Terraria's prompt has no line break of its own.
        let line = line.trim_end().trim_start_matches(": ");
        if line == self.command() {
            return Some(Heard::Echo);
        }
        match self {
            Self::Factorio => {
                let count = between(line, "Online players (", "):").and_then(number);
                let name = || between(line, "  ", " (online)").map(|name| Heard::Names(vec![name.to_owned()]));
                count.map(|online| Heard::Count(online, None)).or_else(name)
            }
            Self::Terraria => {
                let count = match line {
                    "No players connected." => Some(0),
                    "1 player connected." => Some(1),
                    _ => between(line, "", " players connected.").and_then(number),
                };
                count.map(|online| Heard::Count(online, None)).or_else(|| address(line))
            }
            Self::Tshock => match line {
                "Server executed: /playing." => Some(Heard::Echo),
                "There are currently no players online." => Some(Heard::Count(0, None)),
                _ => tshock(line).or_else(|| listed(line, counted?)),
            },
            Self::DontStarve => dont_starve(line),
        }
    }
}

/// `Name (address:port)`
fn address(line: &str) -> Option<Heard> {
    let (name, address) = line.strip_suffix(')')?.rsplit_once(" (")?;
    address.parse::<SocketAddr>().ok().map(|_| Heard::Names(vec![name.to_owned()]))
}

/// `Online Players (2/8)`
fn tshock(line: &str) -> Option<Heard> {
    let (online, max) = between(line, "Online Players (", ")")?.split_once('/')?;
    Some(Heard::Count(number(online)?, number(max)))
}

/// `Alice, Bob` for two players; a longer list goes over several lines and stays on the console. A message that got
/// between, such as `Alice: hello`, does not read as a name.
fn listed(line: &str, online: u32) -> Option<Heard> {
    let name = |text: &str| text.chars().count() <= MAX_NAME && !text.starts_with('<') && !text.contains(": ");
    let names: Vec<String> = line.split(", ").map(str::to_owned).collect();
    let fits = online > 0 && names.len() == online as usize && names.iter().all(|text| name(text));
    fits.then_some(Heard::Names(names))
}

/// `[00:01:02]: demand-players 2`
fn dont_starve(line: &str) -> Option<Heard> {
    let (time, text) = line.strip_prefix('[')?.split_once("]: ")?;
    if !time.chars().all(|c| c.is_ascii_digit() || c == ':') {
        return None;
    }
    if text.starts_with("RemoteCommandInput: ") && text.contains(DONT_STARVE_ANSWER) {
        return Some(Heard::Echo);
    }
    let online = number(text.strip_prefix(DONT_STARVE_ANSWER)?)?;
    Some(Heard::Count(online, None))
}

fn between<'a>(line: &'a str, before: &str, after: &str) -> Option<&'a str> {
    line.strip_prefix(before)?.strip_suffix(after)
}

/// Digits only, where `parse` alone also takes a sign.
fn number(text: &str) -> Option<u32> {
    text.bytes().all(|b| b.is_ascii_digit()).then(|| text.parse().ok())?
}
