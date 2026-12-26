//! Which query counts a server's players, from the control plane's spec or the container's label.

use demand_protocol::v1::{PlayerQuery, ServerSpec};

/// A spec naming more query ports than this is not one the control plane writes.
const MAX_PORTS: usize = 4;

/// The queries this agent runs, with their names in the container's label.
const NAMES: [(PlayerQuery, &str); 13] = [
    (PlayerQuery::MinecraftSlp, "minecraft-slp"),
    (PlayerQuery::BedrockPing, "bedrock-ping"),
    (PlayerQuery::A2s, "a2s"),
    (PlayerQuery::Palworld, "palworld"),
    (PlayerQuery::Satisfactory, "satisfactory"),
    (PlayerQuery::ArkAscended, "ark-ascended"),
    (PlayerQuery::Teamspeak, "teamspeak"),
    (PlayerQuery::Mumble, "mumble"),
    (PlayerQuery::FactorioConsole, "factorio-console"),
    (PlayerQuery::TerrariaConsole, "terraria-console"),
    (PlayerQuery::TshockConsole, "tshock-console"),
    (PlayerQuery::DontStarveConsole, "dont-starve-console"),
    (PlayerQuery::Quake, "quake"),
];

/// What the control plane may ask this agent for.
pub fn queries() -> impl Iterator<Item = PlayerQuery> {
    NAMES.into_iter().map(|(query, _)| query)
}

/// How to count a server's players; kept on its container so an adopted server is polled the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    pub query: PlayerQuery,
    /// Never empty.
    pub ports: Vec<u16>,
    /// The container's variable with the password or token. Only its name is kept: the value stays where it is.
    pub secret: Option<String>,
}

impl Probe {
    pub fn of(spec: &ServerSpec) -> Option<Self> {
        name(spec.players())?;
        let wanted = if spec.query_ports.is_empty() { std::slice::from_ref(&spec.port) } else { &spec.query_ports };
        let ports: Vec<u16> = wanted.iter().filter_map(|number| port(*number)).take(MAX_PORTS).collect();
        let secret = Some(spec.query_secret.clone()).filter(|name| !name.is_empty());
        (!ports.is_empty()).then_some(Self { query: spec.players(), ports, secret })
    }

    /// The label value written on the container: `name:port,port` and `:VARIABLE` for a secret.
    pub fn label(&self) -> String {
        let ports = self.ports.iter().map(u16::to_string).collect::<Vec<_>>().join(",");
        let secret = self.secret.iter().map(|name| format!(":{name}")).collect::<String>();
        format!("{}:{ports}{secret}", name(self.query).unwrap_or_default())
    }

    pub fn parse(label: &str) -> Option<Self> {
        let mut parts = label.splitn(3, ':');
        let kind = parts.next()?;
        let (query, _) = NAMES.into_iter().find(|(_, name)| *name == kind)?;
        let ports = parts.next()?.split(',').map(str::parse).collect::<Result<_, _>>().ok()?;
        Some(Self { query, ports, secret: parts.next().map(str::to_owned) })
    }
}

fn name(query: PlayerQuery) -> Option<&'static str> {
    NAMES.into_iter().find(|(known, _)| *known == query).map(|(_, name)| name)
}

fn port(number: u32) -> Option<u16> {
    u16::try_from(number).ok().filter(|port| *port != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_survives_the_containers_label() {
        let spec = |players: PlayerQuery, query_ports| ServerSpec {
            port: 2456,
            players: players.into(),
            query_ports,
            ..ServerSpec::default()
        };
        let secret = |spec| ServerSpec { query_secret: "ADMIN_PASSWORD".into(), ..spec };
        for (spec, label) in [
            (spec(PlayerQuery::MinecraftSlp, vec![]), "minecraft-slp:2456"),
            (spec(PlayerQuery::BedrockPing, vec![]), "bedrock-ping:2456"),
            (spec(PlayerQuery::A2s, vec![]), "a2s:2456"),
            (spec(PlayerQuery::A2s, vec![2457, 0, 70_000, 2456]), "a2s:2457,2456"),
            (secret(spec(PlayerQuery::Palworld, vec![8212])), "palworld:8212:ADMIN_PASSWORD"),
        ] {
            let probe = Probe::of(&spec).unwrap();
            assert_eq!(probe.label(), label);
            assert_eq!(Probe::parse(label), Some(probe));
        }
        assert_eq!(Probe::of(&spec(PlayerQuery::A2s, vec![0])), None);
        assert_eq!(Probe::of(&spec(PlayerQuery::Unspecified, vec![])), None);
        assert_eq!(Probe::parse("chess:27015"), None);
    }
}
