use std::net::Ipv4Addr;

use demand_protocol::v1::CountryRanges;

use super::*;

const FRANKFURT: &str = "8.8.4.4";
const MOSCOW: &str = "1.0.0.1";

/// `play.example.com`: Moscow for 5.0.0.0 to 5.0.255.255, Frankfurt for everyone else.
fn zones() -> Zones {
    let answer = |address: &str, port, countries: &[&str]| NameAnswer {
        address: address.into(),
        port,
        countries: countries.iter().map(|code| (*code).to_owned()).collect(),
    };
    Zones::new(NameSet {
        addresses: Vec::new(),
        names: vec![ServedName {
            host: "play.example.com".into(),
            name_servers: vec!["ns1-play.example.com".into(), "ns2-play.example.com".into()],
            services: vec!["_minecraft._tcp".into()],
            answers: vec![answer(FRANKFURT, 25565, &[]), answer(MOSCOW, 25570, &["BY", "RU"])],
            ttl: 60,
        }],
        countries: vec![CountryRanges {
            code: "RU".into(),
            v4: vec![0x0100_0000, 0x0100_00ff, 0x0500_0000, 0x0500_ffff],
            v6: vec![],
        }],
    })
}

fn question(name: &str, kind: RecordType) -> Message {
    let mut query = Message::query();
    query.queries.push(Query::query(Name::from_ascii(name).unwrap(), kind));
    query
}

fn ask(query: &Message, resolver: &str) -> Message {
    let answer = zones().answer(&query.to_vec().unwrap(), resolver.parse().unwrap()).unwrap();
    Message::from_vec(&answer).unwrap()
}

fn address(message: &Message) -> String {
    message.answers.iter().map(|record| record.data.to_string()).collect::<Vec<_>>().join(" ")
}

#[test]
fn a_player_gets_the_bridge_of_their_country_and_its_port() {
    let host = question("play.example.com.", RecordType::A);
    assert_eq!(address(&ask(&host, "5.0.7.1")), MOSCOW);
    assert_eq!(address(&ask(&host, "5.1.0.0")), FRANKFURT);
    assert_eq!(address(&ask(&host, "::ffff:5.0.255.255")), MOSCOW);

    let service = question("_minecraft._tcp.play.example.com.", RecordType::SRV);
    assert_eq!(address(&ask(&service, "5.0.7.1")), "0 5 25570 play.example.com.");
    assert_eq!(address(&ask(&service, "9.9.9.9")), "0 5 25565 play.example.com.");
}

#[test]
fn the_network_a_resolver_names_counts_instead_of_its_own() {
    for (prefix, scope) in [(24, 24), (15, 24), (32, 32)] {
        let mut query = question("play.example.com.", RecordType::A);
        let mut edns = Edns::new();
        edns.options_mut().insert(EdnsOption::Subnet(ClientSubnet::new(Ipv4Addr::new(5, 0, 0, 0).into(), prefix, 0)));
        query.edns = Some(edns);
        let reply = ask(&query, "9.9.9.9");
        assert_eq!(address(&reply), MOSCOW);
        let holds = subnet(&reply).map(|subnet| subnet.scope_prefix());
        assert_eq!(holds, Some(scope), "a resolver must not give it to the players of another network");
    }
}

#[test]
fn it_speaks_for_its_own_names_only() {
    let reply = ask(&question("PLAY.example.com.", RecordType::NS), "9.9.9.9");
    assert!(reply.metadata.authoritative);
    assert_eq!(address(&reply), "ns1-play.example.com. ns2-play.example.com.");

    let code = |name: &str, kind| {
        let reply = ask(&question(name, kind), "9.9.9.9");
        (reply.metadata.response_code, reply.answers.len(), reply.authorities.len())
    };
    assert_eq!(code("play.example.com.", RecordType::AAAA), (ResponseCode::NoError, 0, 1));
    assert_eq!(code("_tcp.play.example.com.", RecordType::A), (ResponseCode::NoError, 0, 1));
    assert_eq!(code("other.play.example.com.", RecordType::A), (ResponseCode::NXDomain, 0, 1));
    assert_eq!(code("example.com.", RecordType::A), (ResponseCode::Refused, 0, 0));

    let answer = Message::response(1, OpCode::Query).to_vec().unwrap();
    assert!(zones().answer(&answer, "9.9.9.9".parse().unwrap()).is_none(), "answers are never answered");
}
