//! Starts over a fake fleet: room under races, swaps, and what a failed stop leaves.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use tokio::sync::Notify;
use voltrs::{Error, Result};

use super::admission::{Admission, Fleet, Launch, Started};
use crate::room::domain::{Grounds, Holding, Member, Site, SwapStage, Target};
use crate::servers::domain::{Server, ServerState};

const IDLE: Holding = Holding::Online(Some(0));

/// Three servers of 2000 MiB on a machine with room for one, whose agent reports a start only when told to.
#[derive(Clone)]
struct Fake {
    target: Target,
    holding: Arc<Mutex<HashMap<String, Holding>>>,
    calls: Arc<Mutex<Vec<String>>>,
    /// The agent reports starts at once instead of on `report`.
    prompt: bool,
    report: Arc<Notify>,
    /// Lets the stopping servers go down.
    down: Arc<Notify>,
    stop_fails: bool,
}

impl Fake {
    fn new(up: &[(&str, Holding)]) -> Self {
        let fake = Self {
            target: Target::Current,
            holding: Arc::default(),
            calls: Arc::default(),
            prompt: false,
            report: Arc::default(),
            down: Arc::default(),
            stop_fails: false,
        };
        for id in ["a", "b", "c"] {
            fake.set(id, Holding::Off);
        }
        for (id, holding) in up {
            fake.set(id, *holding);
        }
        fake
    }

    fn set(&self, id: &str, holding: Holding) {
        self.holding.lock().unwrap().insert(id.to_owned(), holding);
    }

    fn call(&self, what: String) {
        self.calls.lock().unwrap().push(what);
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    async fn until(&self, call: &str) {
        let seen = async {
            while !self.calls().iter().any(|made| made == call) {
                tokio::time::sleep(Duration::from_millis(1)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(5), seen).await.unwrap_or_else(|_| panic!("no {call}"));
    }
}

#[async_trait]
impl Fleet for Fake {
    async fn grounds(&self, server: &Server) -> Result<Grounds> {
        let seen = self.holding.lock().unwrap().clone();
        let members = seen.iter().map(|(id, holding)| Member {
            id: id.clone(),
            name: id.clone(),
            memory_mb: 2000,
            limited: false,
            holding: *holding,
            may_stop: true,
            may_see: true,
        });
        let site = Site { target: self.target.clone(), members: members.collect(), memory: Some((3000, 2000)) };
        // Another start gets its chance between looking and deciding.
        tokio::task::yield_now().await;
        Ok(Grounds {
            server_id: server.id.clone(),
            holding: seen.get(&server.id).copied().unwrap_or(Holding::Off),
            max_running: None,
            sites: vec![site],
        })
    }
    async fn check(&self, _: &Server, _: &Target) -> Result<()> {
        Ok(())
    }
    async fn settle(&self, server: &Server, target: &Target) -> Result<Server> {
        let Target::Own(machine_id) = target else { return Ok(server.clone()) };
        self.call(format!("put {} on {machine_id}", server.id));
        Ok(Server { machine_id: Some(machine_id.clone()), ..server.clone() })
    }
    async fn begin(&self, _: &Server) {}
    async fn stop(&self, id: &str, _: &Server) -> Result<()> {
        self.call(format!("stop {id}"));
        self.set(id, Holding::Stopping);
        Ok(())
    }
    async fn stopped(&self, id: &str) -> Result<()> {
        self.down.notified().await;
        if self.stop_fails {
            return Err(Error::bad_request("a did not stop in time"));
        }
        self.set(id, Holding::Off);
        Ok(())
    }
    async fn launch(&self, server: &Server) -> Result<Launch> {
        self.call(format!("start {}", server.id));
        Ok(Launch::Started)
    }
    async fn settled(&self, server: &Server) {
        if !self.prompt {
            self.report.notified().await;
        }
        self.set(&server.id, Holding::Busy);
        self.call(format!("up {}", server.id));
    }
    async fn end(&self, server: &Server) {
        self.call(format!("end {}", server.id));
    }
}

fn server(id: &str) -> Server {
    Server {
        id: id.into(),
        owner_id: "u".into(),
        name: id.into(),
        egg_id: "egg".into(),
        egg_name: "Egg".into(),
        image: "image".into(),
        memory_mb: 1024,
        machine_id: Some("m".into()),
        auto_placed: false,
        auto_spot: false,
        auto_cloud: false,
        port: 25565,
        idle_after: 10,
        idle_policy: None,
        auto_restart: false,
        own_ports: Vec::new(),
        restore_pending: false,
        eula_accepted: false,
        variables: Vec::new(),
        state: ServerState::Archived,
        created_at: 0,
        updated_at: 0,
    }
}

#[tokio::test]
async fn two_starts_at_once_take_the_same_room_only_once_even_before_the_agent_reports() {
    let (fake, admission) = (Fake::new(&[]), Admission::default());
    let (a, b) = (server("a"), server("b"));
    let (first, second) = tokio::join!(admission.start(fake.clone(), &a), admission.start(fake.clone(), &b));
    assert_eq!(first.unwrap(), Started::Now(Launch::Started));
    assert!(second.unwrap_err().message().contains("a (?)"), "the refusal names who holds the place");
    assert!(admission.start(fake.clone(), &a).await.is_err(), "the same server is not started twice");
    fake.report.notify_one();
    fake.until("up a").await;
    assert!(admission.start(fake.clone(), &b).await.is_err(), "reported, it still holds the place");
    assert_eq!(fake.calls(), ["start a", "up a"]);
}

#[tokio::test]
async fn a_swap_starts_the_new_server_only_once_the_idle_one_is_offline() {
    let fake = Fake { prompt: true, ..Fake::new(&[("a", IDLE)]) };
    let admission = Admission::default();
    let started = admission.start(fake.clone(), &server("b")).await.unwrap();
    assert_eq!(started, Started::AfterStopping(vec!["a".into()]));
    fake.until("stop a").await;
    assert_eq!(admission.slots.swap("b").unwrap().stage, SwapStage::Stopping);
    let third = admission.start(fake.clone(), &server("c")).await.unwrap_err();
    assert!(third.message().contains("b (?)"), "the place already belongs to the server that waits for it");
    assert!(admission.start(fake.clone(), &server("a")).await.is_err(), "nor can the old one come back");
    assert_eq!(fake.calls(), ["stop a"]);
    fake.down.notify_one();
    fake.until("end b").await;
    assert_eq!(fake.calls(), ["stop a", "start b", "up b", "end b"]);
    assert!(admission.slots.swap("b").is_none());
    assert_eq!(admission.slots.slept_for("a").as_deref(), Some("b"));
    fake.set("b", Holding::Off);
    admission.start(fake.clone(), &server("a")).await.unwrap();
    assert!(admission.slots.slept_for("a").is_none(), "awake again");
}

#[tokio::test]
async fn a_server_without_a_machine_belongs_to_the_one_that_makes_room_before_anyone_else_can_take_it() {
    let own = Target::Own("m".into());
    let fake = Fake { prompt: true, target: own, ..Fake::new(&[("a", IDLE)]) };
    let admission = Admission::default();
    admission.start(fake.clone(), &server("b")).await.unwrap();
    assert_eq!(fake.calls(), ["put b on m"]);
    fake.down.notify_one();
    fake.until("end b").await;
    assert_eq!(fake.calls(), ["put b on m", "stop a", "start b", "up b", "end b"]);
}

#[tokio::test]
async fn a_stop_that_fails_starts_nothing_and_leaves_the_place_as_the_machines_report_it() {
    let fake = Fake { prompt: true, stop_fails: true, ..Fake::new(&[("a", IDLE)]) };
    let admission = Admission::default();
    admission.start(fake.clone(), &server("b")).await.unwrap();
    fake.down.notify_one();
    fake.until("end b").await;
    let swap = admission.slots.swap("b").unwrap();
    assert_eq!((swap.stage, swap.error.as_deref()), (SwapStage::Failed, Some("a did not stop in time")));
    // The old server came down after all: the next start needs no swap and clears the error.
    fake.set("a", Holding::Off);
    let again = admission.start(fake.clone(), &server("b")).await.unwrap();
    assert_eq!(again, Started::Now(Launch::Started));
    assert!(admission.slots.swap("b").is_none());
}

#[tokio::test]
async fn a_start_called_off_while_it_waits_never_happens() {
    let fake = Fake { prompt: true, ..Fake::new(&[("a", IDLE)]) };
    let admission = Admission::default();
    admission.start(fake.clone(), &server("b")).await.unwrap();
    fake.until("stop a").await;
    assert!(admission.slots.cancel("b"));
    fake.down.notify_one();
    fake.until("end b").await;
    assert_eq!(fake.calls(), ["stop a", "end b"]);
}
