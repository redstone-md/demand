//! The agents of bridge machines as name servers: telling them their names, and asking them like a resolver would.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use async_trait::async_trait;
use demand_protocol::v1::{ControlMessage, CountryRanges, Feature, NameSet, control_message};
use hickory_proto::op::{Message, Query, ResponseCode};
use hickory_proto::rr::{Name, RecordType};
use tokio::net::UdpSocket;
use tokio::sync::Mutex;
use tokio::time::Instant;
use voltrs::AppHandle;

use super::countries::Countries;
use crate::domains::application::NameServers;
use crate::machines::Machines;
use crate::machines::application::Outbound;

const PORT: u16 = 53;
/// UDP may lose a question.
const TRIES: u32 = 3;
const PATIENCE: Duration = Duration::from_secs(1);

pub struct Agents {
    app: AppHandle,
    countries: Countries,
    /// The last set of each machine, and the connection it went over: an agent that connects again may have started
    /// anew and know nothing.
    told: Mutex<HashMap<String, (Outbound, NameSet)>>,
}

impl Agents {
    pub fn new(app: AppHandle, http: reqwest::Client) -> Self {
        Self { app, countries: Countries::new(http), told: Mutex::default() }
    }
}

#[async_trait]
impl NameServers for Agents {
    fn ready(&self) -> Vec<String> {
        self.app.state::<Machines>().service.live().having(Feature::NameServer)
    }

    async fn serve(&self, id: &str, set: NameSet) -> bool {
        let mut told = self.told.lock().await;
        let Some(outbound) = self.app.state::<Machines>().service.live().outbound(id) else {
            told.remove(id);
            return false;
        };
        if told.get(id).is_some_and(|(over, last)| over.same_channel(&outbound) && *last == set) {
            return false;
        }
        let message = ControlMessage { body: Some(control_message::Body::NameSet(set.clone())) };
        if outbound.send(Ok(message)).await.is_err() {
            return false;
        }
        told.insert(id.to_owned(), (outbound, set));
        true
    }

    async fn ranges(&self, codes: Vec<String>) -> Vec<CountryRanges> {
        self.countries.ranges(&codes).await
    }

    async fn answers(&self, ip: IpAddr, host: &str) -> bool {
        for _ in 0..TRIES {
            let next = Instant::now() + PATIENCE;
            if let Ok(Some(())) = tokio::time::timeout_at(next, ask(SocketAddr::new(ip, PORT), host)).await {
                return true;
            }
            // A closed port is refused at once, and may be about to open.
            tokio::time::sleep_until(next).await;
        }
        false
    }
}

/// Asks for the address of `host`; `None` for anything but an answer to exactly that.
async fn ask(server: SocketAddr, host: &str) -> Option<()> {
    let from: IpAddr = if server.is_ipv4() { Ipv4Addr::UNSPECIFIED.into() } else { Ipv6Addr::UNSPECIFIED.into() };
    let socket = UdpSocket::bind((from, 0)).await.ok()?;
    socket.connect(server).await.ok()?;
    let mut query = Message::query();
    query.queries.push(Query::query(Name::from_ascii(format!("{host}.")).ok()?, RecordType::SOA));
    socket.send(&query.to_vec().ok()?).await.ok()?;
    let mut answer = [0; 1500];
    let length = socket.recv(&mut answer).await.ok()?;
    let answer = Message::from_vec(&answer[..length]).ok()?;
    let right = answer.metadata.id == query.metadata.id
        && answer.metadata.authoritative
        && answer.metadata.response_code == ResponseCode::NoError
        && !answer.answers.is_empty();
    right.then_some(())
}
