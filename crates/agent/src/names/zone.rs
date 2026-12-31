//! What is said about a name: the whole answer to one DNS query, apart from sockets.

use std::net::IpAddr;

use demand_protocol::v1::{NameAnswer, NameSet, ServedName};
use hickory_proto::op::{Edns, Message, MessageType, OpCode, Query, ResponseCode};
use hickory_proto::rr::rdata::opt::{ClientSubnet, EdnsCode, EdnsOption};
use hickory_proto::rr::rdata::{NS, SOA, SRV};
use hickory_proto::rr::{DNSClass, Name, RData, Record, RecordType};

use super::places::Places;

/// The largest UDP answer promised; none comes near it.
const PAYLOAD: u16 = 1232;
/// Seconds: the timers of a secondary server, which there is none of.
const REFRESH: i32 = 3600;

/// The names served, ready to be looked up.
#[derive(Default)]
pub struct Zones {
    served: Vec<Served>,
    places: Places,
}

struct Served {
    host: Name,
    servers: Vec<Name>,
    services: Vec<Name>,
    answers: Vec<NameAnswer>,
    ttl: u32,
}

impl Zones {
    /// Names that cannot be written in DNS are left out.
    pub fn new(set: NameSet) -> Self {
        let served = set.names.into_iter().filter_map(|name| Served::new(name).ok()).collect();
        Self { served, places: Places::new(set.countries) }
    }

    /// The answer to `query` from `resolver`; `None` for what is not a query and gets no answer at all.
    pub fn answer(&self, query: &[u8], resolver: IpAddr) -> Option<Vec<u8>> {
        let query = Message::from_vec(query).ok()?;
        // An answer to an answer could go back and forth forever.
        if query.metadata.message_type != MessageType::Query {
            return None;
        }
        let mut reply = Message::response(query.metadata.id, query.metadata.op_code);
        reply.metadata.recursion_desired = query.metadata.recursion_desired;
        let subnet = subnet(&query);
        if query.edns.is_some() {
            let mut edns = Edns::new();
            edns.set_max_payload(PAYLOAD);
            if let Some(asked) = subnet {
                // A wide network can lie in several countries, so the answer holds for a small part of it only.
                let known = if asked.addr().is_ipv4() { 24 } else { 56 };
                let scope = if asked.source_prefix() == 0 { 0 } else { asked.source_prefix().max(known) };
                let same = ClientSubnet::new(asked.addr(), asked.source_prefix(), scope);
                edns.options_mut().insert(EdnsOption::Subnet(same));
            }
            reply.edns = Some(edns);
        }
        let client = subnet.filter(|subnet| subnet.source_prefix() > 0).map_or(resolver, |subnet| subnet.addr());
        reply.metadata.response_code = match (query.metadata.op_code, query.queries.as_slice()) {
            (OpCode::Query, [question]) => {
                reply.queries.push(question.clone());
                self.fill(&mut reply, question, client)
            }
            (OpCode::Query, _) => ResponseCode::FormErr,
            _ => ResponseCode::NotImp,
        };
        reply.to_vec().ok()
    }

    fn fill(&self, reply: &mut Message, question: &Query, client: IpAddr) -> ResponseCode {
        let served = self.served.iter().find(|served| served.host.zone_of(&question.name));
        let Some(served) = served.filter(|_| question.query_class == DNSClass::IN) else {
            return ResponseCode::Refused;
        };
        reply.metadata.authoritative = true;
        let (known, found) = served.records(question, self.places.choose(&served.answers, client));
        if found.is_empty() {
            reply.authorities.push(served.authority());
        }
        reply.answers =
            found.into_iter().map(|data| Record::from_rdata(question.name.clone(), served.ttl, data)).collect();
        if known { ResponseCode::NoError } else { ResponseCode::NXDomain }
    }
}

impl Served {
    fn new(name: ServedName) -> Result<Self, hickory_proto::ProtoError> {
        let host = fully(&name.host)?;
        Ok(Self {
            servers: name.name_servers.iter().map(|server| fully(server)).collect::<Result<_, _>>()?,
            services: name
                .services
                .iter()
                .map(|service| fully(&format!("{service}.{}", name.host)))
                .collect::<Result<_, _>>()?,
            host,
            answers: name.answers,
            ttl: name.ttl,
        })
    }

    /// Whether the name asked for exists, and what it has of the kind asked for.
    fn records(&self, question: &Query, bridge: Option<&NameAnswer>) -> (bool, Vec<RData>) {
        let (name, kind) = (&question.name, question.query_type);
        if *name == self.host {
            let address = bridge.and_then(|bridge| bridge.address.parse::<IpAddr>().ok()).map(RData::from);
            let found = match kind {
                RecordType::NS => self.servers.iter().map(|server| RData::NS(NS(server.clone()))).collect(),
                RecordType::SOA => vec![self.start()],
                // One record is enough for ANY; see RFC 8482.
                RecordType::A | RecordType::AAAA | RecordType::ANY => {
                    address.into_iter().filter(|data| kind == RecordType::ANY || data.record_type() == kind).collect()
                }
                _ => Vec::new(),
            };
            return (true, found);
        }
        if !self.services.contains(name) {
            // `_tcp.<host>` has no records, but something below it.
            return (self.services.iter().any(|service| name.zone_of(service)), Vec::new());
        }
        let port = bridge.and_then(|bridge| u16::try_from(bridge.port).ok());
        let wanted = matches!(kind, RecordType::SRV | RecordType::ANY);
        let service = port.filter(|_| wanted).map(|port| RData::SRV(SRV::new(0, 5, port, self.host.clone())));
        (true, service.into_iter().collect())
    }

    fn start(&self) -> RData {
        let first = self.servers.first().unwrap_or(&self.host).clone();
        RData::SOA(SOA::new(first, self.host.clone(), 1, REFRESH, REFRESH, REFRESH, self.ttl))
    }

    /// Says for how long resolvers may remember that there is nothing.
    fn authority(&self) -> Record {
        Record::from_rdata(self.host.clone(), self.ttl, self.start())
    }
}

fn fully(name: &str) -> Result<Name, hickory_proto::ProtoError> {
    Name::from_ascii(format!("{}.", name.trim_end_matches('.')))
}

/// The player's network, which large public resolvers add to their question.
fn subnet(query: &Message) -> Option<ClientSubnet> {
    match query.edns.as_ref()?.option(EdnsCode::Subnet)? {
        EdnsOption::Subnet(subnet) => Some(*subnet),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
