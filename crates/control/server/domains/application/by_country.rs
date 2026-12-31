//! Names that send each player to the bridge of their country. A DNS provider answers everyone alike, so Demand hands
//! such a name over to the bridges themselves: each answers DNS for it, and who cannot reach one asks another.

use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::PoisonError;

use async_trait::async_trait;
use demand_protocol::v1::{CountryRanges, NameAnswer, NameSet, ServedName};
use voltrs::{Error, Result};

use super::reconcile::{Outcome, endpoint};
use super::{DomainService, Target};
use crate::domains::domain::{
    BY_COUNTRY, DesiredRecord, DnsZone, ServerDomain, TTL, delegated, fqdn, name_server, publishable,
};

/// Said until the bridges were told about the name and answer for it.
const CHECKING: &str = "Checking that the bridges answer for this name; this takes a few seconds.";
/// The 63 characters of a label without those of `ns1-`.
const MAX_LABEL: usize = 59;
const ALL_OFFLINE: &str = "Waiting for one of the server's bridges to connect.";

/// A bridge a name by country can lead to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Way {
    pub machine_id: String,
    /// The machine's name.
    pub machine: String,
    /// `None` while the machine is offline, or without an address on the internet.
    pub ip: Option<IpAddr>,
    pub port: u16,
    /// Empty for the first bridge, which gets everyone else.
    pub countries: Vec<String>,
    /// The agent is too old to answer DNS.
    pub outdated: bool,
}

/// The agents, as name servers; tests hand in a stand-in.
#[async_trait]
pub trait NameServers: Send + Sync {
    /// The connected machines that can answer DNS.
    fn ready(&self) -> Vec<String>;
    /// Makes machine `id` answer for exactly `set`; true when it had another one.
    async fn serve(&self, id: &str, set: NameSet) -> bool;
    /// Where these countries are; without the ones that are not known.
    async fn ranges(&self, codes: Vec<String>) -> Vec<CountryRanges>;
    /// Whether resolvers get an answer for `host` at `ip`.
    async fn answers(&self, ip: IpAddr, host: &str) -> bool;
}

impl Target {
    /// What the records point at, as `applied_address` spells it; `None` while it is unknown.
    pub fn points_at(&self) -> Option<String> {
        if self.ways.is_empty() {
            return self.address.as_ref().and_then(endpoint);
        }
        let places: Vec<String> = self.servers().map(|(at, way, ip)| format!("{at} {ip}:{}", way.port)).collect();
        // Never the same as the plain address of one of them.
        (!places.is_empty()).then(|| format!("{BY_COUNTRY}: {}", places.join(", ")))
    }

    /// The records of `host`, as far as a check for others' needs them: whichever bridges are up right now.
    pub(super) fn hand_over_of(&self, host: &str) -> Vec<DesiredRecord> {
        let all: Vec<_> = (1..=self.ways.len()).map(|at| (at, IpAddr::V4(Ipv4Addr::UNSPECIFIED))).collect();
        delegated(host, &all)
    }

    /// The bridges that are up, each with its place among all of them, from 1.
    fn servers(&self) -> impl Iterator<Item = (usize, &Way, IpAddr)> {
        self.ways.iter().enumerate().filter_map(|(at, way)| Some((at + 1, way, way.ip.filter(|ip| publishable(*ip))?)))
    }
}

/// The hosts of its name servers put a few characters before a name.
pub(super) fn check_by_country(name: &str) -> Result<()> {
    match name.split('.').next().is_some_and(|label| label.len() > MAX_LABEL) {
        true => Err(Error::validation([("name", format!("Use at most {MAX_LABEL} characters to lead by country."))])),
        false => Ok(()),
    }
}

impl DomainService {
    /// Applies a name the owner just chose. The bridges do not know one by country yet, so it follows with the next
    /// pass, which is asked for at once.
    pub(super) async fn first(
        &self,
        zone: &DnsZone,
        domain: &mut ServerDomain,
        target: &Target,
        journal: Option<&mut ServerDomain>,
    ) -> Outcome {
        if target.ways.is_empty() {
            return self.apply(zone, domain, target, journal).await;
        }
        self.hurry.notify_one();
        Outcome::Waiting(CHECKING.to_owned())
    }

    pub(super) fn name_servers(&self) -> Result<&dyn NameServers> {
        self.name_servers.get().map(AsRef::as_ref).ok_or_else(|| Error::internal("domains started before machines"))
    }

    /// Tells every bridge which names by country it answers for; true when one of them learnt something new.
    pub async fn publish(&self) -> Result<bool> {
        let mut sets: HashMap<String, NameSet> = HashMap::new();
        let mut published = HashSet::new();
        for domain in self.domains.all().await? {
            if domain.is_cleanup() || domain.leads_to.as_deref() != Some(BY_COUNTRY) {
                continue;
            }
            let Some(zone) = self.zones.get(&domain.zone_id).await? else { continue };
            let Some(target) = self.directory()?.target(&domain.server_id, domain.leads_to.as_deref()).await? else {
                continue;
            };
            let host = fqdn(&domain.name, &zone.name)?;
            published.insert((host.clone(), target.points_at()));
            let name = served(host, &target);
            for (_, way, ip) in target.servers() {
                let set = sets.entry(way.machine_id.clone()).or_default();
                set.names.push(name.clone());
                set.addresses.push(ip.to_string());
            }
        }
        let agents = self.name_servers()?;
        let mut news = false;
        for machine_id in agents.ready() {
            let mut set = sets.remove(&machine_id).unwrap_or_default();
            set.addresses.sort_unstable();
            set.addresses.dedup();
            let mut codes: Vec<String> =
                set.names.iter().flat_map(|name| &name.answers).flat_map(|answer| answer.countries.clone()).collect();
            codes.sort_unstable();
            codes.dedup();
            if !codes.is_empty() {
                set.countries = agents.ranges(codes).await;
            }
            news |= agents.serve(&machine_id, set).await;
        }
        *self.published.lock().unwrap_or_else(PoisonError::into_inner) = published;
        Ok(news)
    }

    /// Hands the name over to the bridges that answer for it. While none does, its records stay as they are.
    pub(super) async fn hand_over(&self, zone: &DnsZone, domain: &mut ServerDomain, target: &Target) -> Outcome {
        let (host, agents) = match (fqdn(&domain.name, &zone.name), self.name_servers()) {
            (Ok(host), Ok(agents)) => (host, agents),
            (Err(error), _) | (_, Err(error)) => return Outcome::Failed(error.message().to_owned()),
        };
        // Saved or changed since the bridges were last told: asking them now would blame their firewalls.
        let news = (host.clone(), target.points_at());
        if target.points_at().is_some()
            && !self.published.lock().unwrap_or_else(PoisonError::into_inner).contains(&news)
        {
            return Outcome::Waiting(CHECKING.to_owned());
        }
        let asked = target.servers().map(|(at, way, ip)| {
            let host = &host;
            async move { (at, way, ip, !way.outdated && agents.answers(ip, host).await) }
        });
        let asked = futures_util::future::join_all(asked).await;
        if asked.is_empty() {
            return Outcome::Waiting(ALL_OFFLINE.to_owned());
        }
        let silent: Vec<&Way> = asked.iter().filter(|(.., answers)| !answers).map(|(_, way, ..)| *way).collect();
        let up: Vec<(usize, IpAddr)> =
            asked.iter().filter(|(.., answers)| *answers).map(|(at, _, ip, _)| (*at, *ip)).collect();
        if up.is_empty() {
            return Outcome::Failed(why(&silent));
        }
        match self.write(zone, domain, &host, &delegated(&host, &up), target, None).await {
            Outcome::Applied if !silent.is_empty() => Outcome::Partly(why(&silent)),
            outcome => outcome,
        }
    }
}

fn served(host: String, target: &Target) -> ServedName {
    let answer = |way: &Way, ip: IpAddr| NameAnswer {
        address: ip.to_string(),
        port: way.port.into(),
        countries: way.countries.clone(),
    };
    ServedName {
        name_servers: target.servers().map(|(at, ..)| name_server(&host, at)).collect(),
        services: target.services.clone(),
        answers: target.servers().map(|(_, way, ip)| answer(way, ip)).collect(),
        ttl: TTL,
        host,
    }
}

/// What the owner can do about bridges that do not answer.
fn why(silent: &[&Way]) -> String {
    let named = |ways: Vec<&str>| ways.join(", ");
    let outdated: Vec<&str> = silent.iter().filter(|way| way.outdated).map(|way| way.machine.as_str()).collect();
    match outdated.is_empty() {
        false => format!("Update the agent to answer for names by country: {}.", named(outdated)),
        true => {
            let closed = silent.iter().map(|way| way.machine.as_str()).collect();
            format!("No answer on port 53. Open it for UDP and TCP in the firewall of: {}.", named(closed))
        }
    }
}
