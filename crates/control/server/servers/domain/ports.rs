//! The ports a game needs beside its own: a server list query, voice, a companion app, file downloads.
//! Eggs name most of them in variables such as `QUERY_PORT`; the rest follow the server's port at a fixed distance.

use std::collections::{BTreeMap, BTreeSet, HashSet};

use demand_eggs::{Egg, Variable};

use super::{Server, ServerVariable};

/// Ports below this need root inside the container and clash with the machine's own services.
pub const MIN_PORT: u16 = 1024;

/// Parts of a variable's name that mark a port for administration. Those stay inside the container: they are
/// guarded by a password at best, and often by the egg's default one.
const PRIVATE: [&str; 12] = [
    "RCON",
    "RCPORT",
    "TELNET",
    "SSH",
    "QUERY_HTTP",
    "METRICS",
    "SHUTDOWN",
    "REMOTEAPI",
    "REST_API",
    "XMLRPC",
    "ECHO",
    "TXA",
];

/// Games that use ports at a fixed distance from the server's, by words of the egg's name in lower case.
const OFFSETS: [(&str, &[u16]); 18] = [
    ("7 days", &[1, 2, 3]),
    ("valheim", &[1, 2]),
    ("ark: survival evolved", &[1]),
    ("pixark", &[1]),
    ("arma 3", &[1, 2, 4]),
    ("squad", &[1]),
    ("unturned", &[1]),
    ("core keeper", &[1]),
    ("barotrauma", &[1]),
    ("pavlov", &[400]),
    ("multi theft auto", &[123]),
    ("conan exiles", &[1]),
    ("scum", &[1, 2]),
    ("natural selection 2", &[1, 2]),
    ("sapiens", &[1]),
    ("echoes of elysium", &[1]),
    ("sauerbraten", &[1]),
    ("red eclipse", &[1]),
];

/// Ports a game uses inside its container whatever the server's port is, by words of the egg's name in lower
/// case: the caves of Don't Starve Together and their link, and the Steam ports of Risk of Rain 2.
const FIXED: [(&str, &[u16]); 2] = [("don't starve together", &[11000, 11001]), ("risk of rain 2", &[27016, 27017])];

/// Whether the egg variable `env` holds a port.
fn is_port(env: &str) -> bool {
    // TeamSpeak 3's egg calls its download port FILE_TRANSFER.
    env.ends_with("PORT") || env == "FILE_TRANSFER"
}

/// Which variables of a server are about administration.
#[derive(Clone, Copy)]
struct Privacy {
    /// TeamSpeak's query port is its administration console, unlike a game's.
    teamspeak: bool,
}

impl Privacy {
    /// Reads an egg by its name and variables: an imported egg can have any name.
    fn of<'a>(egg_name: &str, mut envs: impl Iterator<Item = &'a str>) -> Self {
        Self {
            teamspeak: egg_name.to_lowercase().contains("teamspeak") || envs.any(|env| env == "SERVERADMIN_PASSWORD"),
        }
    }

    /// Whether players need the port in `env`.
    fn is_public(self, env: &str) -> bool {
        is_port(env) && !self.is_private(env)
    }

    fn is_private(self, env: &str) -> bool {
        (self.teamspeak && env == "QUERY_PORT") || PRIVATE.iter().any(|part| env.contains(part))
    }
}

fn of_game(table: &[(&str, &'static [u16])], egg_name: &str) -> &'static [u16] {
    let name = egg_name.to_lowercase();
    table.iter().find(|(game, _)| name.contains(game)).map_or(&[], |(_, ports)| ports)
}

/// The server's own port and those at a fixed distance from it.
fn around(egg_name: &str, port: u16) -> impl Iterator<Item = u16> {
    std::iter::once(port).chain(of_game(&OFFSETS, egg_name).iter().filter_map(move |offset| port.checked_add(*offset)))
}

/// Where a port of a server comes from, which is where its owner changes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PortSource {
    /// The server's port, or one that follows it.
    Server,
    /// The egg variable of this name.
    Variable(String),
    /// Opened by the owner.
    Own,
}

impl Server {
    fn privacy(&self) -> Privacy {
        Privacy::of(&self.egg_name, self.variables.iter().map(|variable| variable.env.as_str()))
    }

    /// Every port the server publishes on its machine, with its source.
    pub fn ports(&self) -> BTreeMap<u16, PortSource> {
        let privacy = self.privacy();
        let named = self.variables.iter().filter(|variable| privacy.is_public(&variable.env)).filter_map(|variable| {
            let port = variable.value.trim().parse().ok().filter(|port| *port >= MIN_PORT)?;
            Some((port, PortSource::Variable(variable.env.clone())))
        });
        let own = self.own_ports.iter().map(|own| (own.port, PortSource::Own));
        // The server's own ports last, so they win over a variable with the same number.
        own.chain(named).chain(around(&self.egg_name, self.port).map(|port| (port, PortSource::Server))).collect()
    }

    /// An administration port with the number of a published one, which would publish it too, and its variable.
    pub fn exposed(&self) -> Option<(u16, &str)> {
        let (published, privacy) = (self.ports(), self.privacy());
        let private =
            self.variables.iter().filter(|variable| is_port(&variable.env) && privacy.is_private(&variable.env));
        private
            .filter_map(|variable| Some((variable.value.trim().parse().ok()?, variable.env.as_str())))
            .find(|(port, _)| published.contains_key(port))
    }

    /// The ports it publishes beside its own.
    pub fn extra_ports(&self) -> BTreeSet<u16> {
        self.ports().into_keys().filter(|port| *port != self.port).collect()
    }
}

fn egg_privacy(egg: &Egg) -> Privacy {
    Privacy::of(&egg.name, egg.variables.iter().map(|variable| variable.env.as_str()))
}

/// The administration ports `egg` suggests, which nothing published may share.
fn private_defaults(egg: &Egg) -> impl Iterator<Item = u16> {
    let privacy = egg_privacy(egg);
    let private =
        egg.variables.iter().filter(move |variable| is_port(&variable.env) && privacy.is_private(&variable.env));
    private.filter_map(|variable| variable.default.trim().parse().ok())
}

/// The first port from `first` up that a new server of `egg` can take, those that follow it included.
pub fn free_port(egg: &Egg, first: u16, taken: &HashSet<u16>) -> Option<u16> {
    let held: HashSet<u16> = private_defaults(egg).chain(of_game(&FIXED, &egg.name).iter().copied()).collect();
    let free = |port: u16| !taken.contains(&port) && !held.contains(&port);
    (first..=u16::MAX).find(|port| around(&egg.name, *port).all(free))
}

/// Values for the port variables of a new server on `port`: the egg's defaults, moved up where one is taken, and
/// a number where the egg asks for one without suggesting any.
pub fn suggest(egg: &Egg, port: u16, taken: &HashSet<u16>) -> Vec<ServerVariable> {
    let mut used: HashSet<u16> =
        taken.iter().copied().chain(around(&egg.name, port)).chain(private_defaults(egg)).collect();
    let mut suggest = |variable: &Variable| {
        let default = variable.default.trim();
        let missing = default.is_empty() && variable.rules.iter().any(|rule| rule == "required");
        let first =
            if missing { port.checked_add(1)? } else { default.parse().ok().filter(|port| *port >= MIN_PORT)? };
        if !missing && !egg_privacy(egg).is_public(&variable.env) {
            return None;
        }
        let value = (first..=u16::MAX).find(|port| !used.contains(port))?;
        // The egg may allow only some numbers; then its own default stays.
        variable.check(&value.to_string()).ok()?;
        used.insert(value);
        Some(ServerVariable { env: variable.env.clone(), value: value.to_string() })
    };
    egg.variables.iter().filter(|variable| is_port(&variable.env)).filter_map(&mut suggest).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EGG: &str = r#"{"meta":{"version":"PTDL_v2"},"name":"ARK: Survival Evolved","author":"a@b.c","startup":"run",
        "docker_images":{"Any":"image"},"config":{"stop":"stop"},
        "variables":[
            {"name":"Query","env_variable":"QUERY_PORT","default_value":"27015","rules":"required|integer"},
            {"name":"RCON","env_variable":"RCON_PORT","default_value":"27020","rules":"required|integer"},
            {"name":"Voice","env_variable":"VOICE_PORT","default_value":"","rules":"required|integer"},
            {"name":"Map","env_variable":"SUPPORT_MAP","default_value":"1","rules":"required"}
        ]}"#;

    #[test]
    fn a_second_server_gets_ports_the_first_one_leaves_free() {
        let egg = Egg::parse(EGG).unwrap();
        let taken = HashSet::from([7777, 7778, 27015]);
        // 7776 is free, but the raw port after it is not.
        let port = free_port(&egg, 7776, &taken).unwrap();
        assert_eq!(port, 7779);
        assert_eq!(free_port(&egg, 27019, &taken), Some(27021), "past the RCON port");
        let values = suggest(&egg, port, &taken);
        let values: Vec<_> = values.iter().map(|v| (v.env.as_str(), v.value.as_str())).collect();
        assert_eq!(values, [("QUERY_PORT", "27016"), ("VOICE_PORT", "7781")]);
    }

    #[test]
    fn administration_ports_stay_private() {
        for (egg, env, public) in [
            ("Rust", "APP_PORT", true),
            ("Rust", "RCON_PORT", false),
            ("Teamspeak3 Server", "FILE_TRANSFER", true),
            ("Teamspeak3 Server", "QUERY_PORT", false),
            ("TeamSpeak 6", "TSSERVER_QUERY_SSH_PORT", false),
            ("Squad", "QUERY_PORT", true),
            ("7 Days To Die", "TELNET_PORT", false),
            ("Subnautica", "PORTFORWARD_ENABLE", false),
        ] {
            assert_eq!(Privacy::of(egg, std::iter::empty()).is_public(env), public, "{egg} {env}");
        }
        assert!(!Privacy::of("Voice", ["SERVERADMIN_PASSWORD"].into_iter()).is_public("QUERY_PORT"));
    }
}
