//! Which query counts a server's players, from the control plane's spec or the container's label.

use demand_protocol::v1::{PlayerQuery, ServerSpec};

/// A spec naming more query ports than this is not one the control plane writes.
const MAX_PORTS: usize = 4;

/// How to count a server's players; kept on its container so an adopted server is polled the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Probe {
    MinecraftSlp { port: u16 },
    BedrockPing { port: u16 },
    A2s { ports: Vec<u16> },
}

impl Probe {
    pub fn of(spec: &ServerSpec) -> Option<Self> {
        let port = port(spec.port)?;
        match spec.players() {
            PlayerQuery::MinecraftSlp => Some(Self::MinecraftSlp { port }),
            PlayerQuery::BedrockPing => Some(Self::BedrockPing { port }),
            PlayerQuery::A2s if spec.query_ports.is_empty() => Some(Self::A2s { ports: vec![port] }),
            PlayerQuery::A2s => {
                let ports: Vec<u16> =
                    spec.query_ports.iter().filter_map(|number| self::port(*number)).take(MAX_PORTS).collect();
                (!ports.is_empty()).then_some(Self::A2s { ports })
            }
            PlayerQuery::Unspecified => None,
        }
    }

    /// The label value written on the container.
    pub fn label(&self) -> String {
        match self {
            Self::MinecraftSlp { port } => format!("minecraft-slp:{port}"),
            Self::BedrockPing { port } => format!("bedrock-ping:{port}"),
            Self::A2s { ports } => {
                format!("a2s:{}", ports.iter().map(u16::to_string).collect::<Vec<_>>().join(","))
            }
        }
    }

    pub fn parse(label: &str) -> Option<Self> {
        let (kind, ports) = label.split_once(':')?;
        let ports: Vec<u16> = ports.split(',').map(str::parse).collect::<Result<_, _>>().ok()?;
        match kind {
            "minecraft-slp" => Some(Self::MinecraftSlp { port: *ports.first()? }),
            "bedrock-ping" => Some(Self::BedrockPing { port: *ports.first()? }),
            "a2s" => Some(Self::A2s { ports }),
            _ => None,
        }
    }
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
        for (spec, label) in [
            (spec(PlayerQuery::MinecraftSlp, vec![]), "minecraft-slp:2456"),
            (spec(PlayerQuery::BedrockPing, vec![]), "bedrock-ping:2456"),
            (spec(PlayerQuery::A2s, vec![]), "a2s:2456"),
            (spec(PlayerQuery::A2s, vec![2457, 0, 70_000, 2456]), "a2s:2457,2456"),
        ] {
            let probe = Probe::of(&spec).unwrap();
            assert_eq!(probe.label(), label);
            assert_eq!(Probe::parse(label), Some(probe));
        }
        assert_eq!(Probe::of(&spec(PlayerQuery::A2s, vec![0])), None);
        assert_eq!(Probe::parse("rcon:27015"), None);
    }
}
