//! The records a server should have, and the smallest change from what a zone holds to that. Pure
//! functions, so the rules that keep Demand away from records it did not create are tested without a
//! provider.

use std::net::IpAddr;

/// Seconds resolvers may cache a managed record: a cloud machine that restarts with a new address is
/// reachable by name again within a minute.
pub const TTL: u32 = 60;
/// Starts the comment on every record Demand creates; the id of the name follows.
const MARKER: &str = "managed by Demand ";

/// What a record says. Records of other kinds are never created, only noticed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecordData {
    Address(IpAddr),
    Srv { priority: u16, weight: u16, port: u16, target: String },
}

impl RecordData {
    /// The DNS type: `A`, `AAAA` or `SRV`.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Address(IpAddr::V4(_)) => "A",
            Self::Address(IpAddr::V6(_)) => "AAAA",
            Self::Srv { .. } => "SRV",
        }
    }
}

/// A record the server should have; every one has the `TTL`, no proxying and the server's marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DesiredRecord {
    /// Fully qualified, lower case, without the final dot.
    pub name: String,
    pub data: RecordData,
}

/// A record as the provider holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExistingRecord {
    pub id: String,
    /// The DNS type in upper case, such as `CNAME`.
    pub kind: String,
    pub name: String,
    /// `None` for kinds Demand does not write.
    pub data: Option<RecordData>,
    pub ttl: u32,
    pub proxied: bool,
    pub comment: Option<String>,
}

/// Who a record belongs to, by its comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ownership {
    /// Created by Demand for this name.
    Ours,
    /// Created by Demand for another name.
    OtherName,
    /// Created by someone else; Demand never changes it.
    Unmanaged,
}

/// The changes that turn the zone's records into the desired ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub create: Vec<DesiredRecord>,
    /// Provider ids with what they should say.
    pub update: Vec<(String, DesiredRecord)>,
    pub delete: Vec<String>,
    /// Ids of this server's records that already match.
    pub keep: Vec<String>,
}

impl Plan {
    pub fn is_empty(&self) -> bool {
        self.create.is_empty() && self.update.is_empty() && self.delete.is_empty()
    }
}

/// The comment that marks a record as made for one name of a server.
pub fn marker(domain_id: &str) -> String {
    format!("{MARKER}{domain_id}")
}

pub fn ownership(record: &ExistingRecord, domain_id: &str) -> Ownership {
    match record.comment.as_deref().and_then(|comment| comment.strip_prefix(MARKER)) {
        Some(owner) if owner == domain_id => Ownership::Ours,
        Some(_) => Ownership::OtherName,
        None => Ownership::Unmanaged,
    }
}

/// An A or AAAA record for `host`, and one SRV record per service pointing at it with the port.
pub fn desired(host: &str, ip: IpAddr, port: u16, services: &[String]) -> Vec<DesiredRecord> {
    let mut records = vec![DesiredRecord { name: host.to_owned(), data: RecordData::Address(ip) }];
    records.extend(services.iter().map(|service| DesiredRecord {
        name: format!("{service}.{host}"),
        data: RecordData::Srv { priority: 0, weight: 5, port, target: host.to_owned() },
    }));
    records
}

/// Every name the server's records use, so they can be listed: the host, then its SRV names.
pub fn names(host: &str, services: &[String]) -> Vec<String> {
    std::iter::once(host.to_owned()).chain(services.iter().map(|service| format!("{service}.{host}"))).collect()
}

/// The changes from `existing` to `desired`. Records that are not the server's are left alone, and a name
/// one of them already answers for is a conflict: the error names it.
pub fn plan(domain_id: &str, desired: &[DesiredRecord], existing: &[ExistingRecord]) -> Result<Plan, String> {
    for record in existing.iter().filter(|record| ownership(record, domain_id) != Ownership::Ours) {
        if desired.iter().any(|wanted| same_name(&wanted.name, &record.name) && blocks(&record.kind, &wanted.data)) {
            return Err(record.name.trim_end_matches('.').to_owned());
        }
    }
    let mut plan = Plan::default();
    let mut ours: Vec<&ExistingRecord> =
        existing.iter().filter(|record| ownership(record, domain_id) == Ownership::Ours).collect();
    for wanted in desired {
        let slot =
            ours.iter().position(|record| same_name(&record.name, &wanted.name) && record.kind == wanted.data.kind());
        match slot.map(|index| ours.remove(index)) {
            Some(record) if matches(record, wanted) => plan.keep.push(record.id.clone()),
            Some(record) => plan.update.push((record.id.clone(), wanted.clone())),
            None => plan.create.push(wanted.clone()),
        }
    }
    // What is left is the server's but no longer wanted, such as an A record after a move to IPv6.
    plan.delete = ours.into_iter().map(|record| record.id.clone()).collect();
    Ok(plan)
}

/// Whether a record of `kind` at a name keeps Demand from writing `data` there: a CNAME excludes every
/// other record, a host has one address family's worth of records, and a service one SRV set.
fn blocks(kind: &str, data: &RecordData) -> bool {
    match data {
        RecordData::Address(_) => matches!(kind, "A" | "AAAA" | "CNAME"),
        RecordData::Srv { .. } => matches!(kind, "SRV" | "CNAME"),
    }
}

fn matches(record: &ExistingRecord, wanted: &DesiredRecord) -> bool {
    record.data.as_ref() == Some(&wanted.data) && record.ttl == TTL && !record.proxied
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim_end_matches('.').eq_ignore_ascii_case(b.trim_end_matches('.'))
}
