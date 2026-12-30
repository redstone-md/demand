//! The `Gateway` gRPC service: enrolment, and one session per connected machine.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use demand_protocol::v1::{
    AgentMessage, ControlMessage, EnrolRequest, EnrolResponse, Facts, FetchFile, Runtime, TransferFrame, Welcome,
    agent_message, control_message, gateway_server, transfer_frame,
};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Response, Status, Streaming};
use voltrs::{StatusCode, log};

use super::settling::Settling;
use crate::machines::application::{Attached, HEARTBEAT_SECONDS, Heartbeat, MachineService, REMOVED, TransferSide};
use crate::machines::domain::{BridgeTraffic, Machine, MachineFacts, MachineRuntime, ProcessUsage};

/// How long a new connection may take to say Hello.
const HELLO_WAIT: Duration = Duration::from_secs(10);
/// Three missed heartbeats end a session.
const SILENCE: Duration = Duration::from_secs(3 * HEARTBEAT_SECONDS as u64);
/// How long saving one heartbeat may take before the session gives up on it.
const REPORT_TIMEOUT: Duration = Duration::from_secs(5);
/// An agent sends eight; more would be a misbehaving client filling memory.
const MAX_PROCESSES: usize = 8;
const MAX_PROCESS_NAME: usize = 64;

type Frames = Pin<Box<dyn Stream<Item = Result<TransferFrame, Status>> + Send>>;
type Outbound = Pin<Box<dyn Stream<Item = Result<ControlMessage, Status>> + Send>>;

pub struct Gateway {
    service: Arc<MachineService>,
    settling: Settling,
}

impl Gateway {
    pub fn new(service: Arc<MachineService>) -> Self {
        Self { service, settling: Settling::start() }
    }
}

#[tonic::async_trait]
impl gateway_server::Gateway for Gateway {
    async fn enrol(&self, request: Request<EnrolRequest>) -> Result<Response<EnrolResponse>, Status> {
        let request = request.into_inner();
        let (machine, certificate_pem) = self.service.enrol(&request.token, &request.csr_pem).await.map_err(status)?;
        let ca_pem = self.service.authority().await.map_err(status)?.certificate_pem().to_owned();
        log::info(&format!("machine {} enrolled as {}", machine.name, machine.id));
        Ok(Response::new(EnrolResponse { machine_id: machine.id, machine_name: machine.name, certificate_pem, ca_pem }))
    }

    type ConnectStream = Outbound;

    async fn connect(&self, request: Request<Streaming<AgentMessage>>) -> Result<Response<Outbound>, Status> {
        let machine = self.caller(&request).await?;
        let address = request.remote_addr().map(|address| address.ip().to_canonical());
        let mut inbound = request.into_inner();
        let hello = match tokio::time::timeout(HELLO_WAIT, inbound.message()).await {
            Ok(Ok(Some(AgentMessage { body: Some(agent_message::Body::Hello(hello)) }))) => hello,
            _ => return Err(Status::invalid_argument("the first message must be Hello")),
        };
        let player_queries = hello.player_queries().collect();
        let features = hello.features;
        let facts = facts(hello.facts.unwrap_or_default(), hello.agent_version, hello.watches_preemption);
        if !facts.beside_panel && self.settling.hides(address) {
            return Err(Status::unavailable("the panel has just started and does not see your address yet; try again"));
        }
        let (outbound, receiver) = mpsc::channel(16);
        let attached = self.service.connected(&machine.id, &facts, address, outbound.clone()).await.map_err(status)?;
        self.service.live().set_player_queries(&machine.id, attached.serial, player_queries);
        self.service.live().set_features(&machine.id, attached.serial, features);
        let welcome = Welcome {
            machine_id: machine.id.clone(),
            heartbeat_seconds: HEARTBEAT_SECONDS,
            preemption_watch: self.service.preemption_watch(&machine.id, &facts).await.into(),
        };
        let _ = outbound.send(Ok(ControlMessage { body: Some(control_message::Body::Welcome(welcome)) })).await;
        self.service.deliver_queued(&machine.id).await;
        self.service.ready(&machine.id);
        tokio::spawn(session(self.service.clone(), machine.id, attached, inbound, outbound));
        Ok(Response::new(Box::pin(ReceiverStream::new(receiver))))
    }

    type TransferStream = Frames;

    async fn transfer(&self, request: Request<Streaming<TransferFrame>>) -> Result<Response<Frames>, Status> {
        let machine = self.caller(&request).await?;
        let mut frames = request.into_inner();
        let transfer = match tokio::time::timeout(HELLO_WAIT, frames.message()).await {
            Ok(Ok(Some(TransferFrame { body: Some(transfer_frame::Body::Hello(id)) }))) => id,
            _ => return Err(Status::invalid_argument("the first frame must name the transfer")),
        };
        let side = self.service.join_transfer(&machine.id, &transfer);
        let TransferSide { outbound, inbound, mut open } =
            side.ok_or_else(|| Status::not_found("this transfer is over"))?;
        tokio::spawn(async move {
            let relay = async {
                // Dropping the sender ends the other machine's stream, which tells it that this one is gone.
                while let Ok(Some(frame)) = frames.message().await {
                    if outbound.send(frame).await.is_err() {
                        break;
                    }
                }
            };
            tokio::select! {
                () = relay => {}
                _ = open.changed() => {}
            }
        });
        Ok(Response::new(Box::pin(ReceiverStream::new(inbound).map(Ok))))
    }

    type FetchStream = super::files::Chunks;

    async fn fetch(&self, request: Request<FetchFile>) -> Result<Response<Self::FetchStream>, Status> {
        self.caller(&request).await?;
        super::files::send(&self.service, &request.into_inner().sha512).await.map(Response::new)
    }
}

impl Gateway {
    /// The machine whose certificate the connection presented.
    async fn caller<T>(&self, request: &Request<T>) -> Result<Machine, Status> {
        let certificate = request
            .peer_certs()
            .and_then(|chain| chain.first().cloned())
            .ok_or_else(|| Status::unauthenticated("connect with the machine certificate from enrolment"))?;
        let machine = self.service.by_certificate(&certificate).await.map_err(status)?;
        machine.ok_or_else(|| Status::permission_denied(REMOVED))
    }
}

/// Reads heartbeats until the agent hangs up, goes silent, or the machine is removed or reconnects.
async fn session(
    service: Arc<MachineService>,
    id: String,
    mut attached: Attached,
    mut inbound: Streaming<AgentMessage>,
    outbound: mpsc::Sender<Result<ControlMessage, Status>>,
) {
    // Only heartbeats move the deadline: other messages must not keep a silent agent online.
    let mut deadline = tokio::time::Instant::now() + SILENCE;
    loop {
        tokio::select! {
            _ = &mut attached.kicked => {
                let _ = outbound.send(Err(Status::aborted("the gateway closed this connection"))).await;
                break;
            }
            _ = tokio::time::sleep_until(deadline) => break,
            next = inbound.message() => match next {
                Ok(Some(AgentMessage { body: Some(agent_message::Body::Heartbeat(beat)) })) => {
                    deadline = tokio::time::Instant::now() + SILENCE;
                    // A stalled database must not hold the loop past a kick or the silence deadline.
                    match tokio::time::timeout(REPORT_TIMEOUT, service.reported(&id, attached.serial, heartbeat(beat))).await {
                        Ok(Ok(())) => {}
                        Ok(Err(error)) => log::error(&format!("machine {id} heartbeat: {}", error.message())),
                        Err(_) => log::error(&format!("machine {id} heartbeat: saving took longer than {REPORT_TIMEOUT:?}")),
                    }
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::ServerStatus(server)) })) => {
                    service.server_reported(&id, attached.serial, server);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::ConsoleOutput(output)) })) => {
                    service.console_reported(&id, attached.serial, output);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::PlayerCount(count)) })) => {
                    service.players_reported(&id, attached.serial, count);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::ServerUsages(usages)) })) => {
                    service.live().used(&id, attached.serial, usages.servers);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::FileReply(reply)) })) => {
                    service.file_answered(&id, reply);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::BackupUpdate(update)) })) => {
                    service.backup_answered(&id, update);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::CopyUpdate(update)) })) => {
                    service.copy_answered(&id, update);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::SetAside(aside)) })) => {
                    service.set_aside(&id, &aside);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::ServerCrash(crash)) })) => {
                    service.crash_reported(&id, crash);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::WakeRequest(wake)) })) => {
                    service.wake_requested(&id, &wake.server_id);
                }
                Ok(Some(AgentMessage { body: Some(agent_message::Body::Preempted(_)) })) => {
                    if let Err(error) = service.preempted(&id).await {
                        log::error(&format!("machine {id} interruption: {}", error.message()));
                    }
                }
                Ok(Some(_)) => {}
                _ => break,
            },
        }
    }
    if let Err(error) = service.disconnected(&id, attached.serial).await {
        log::error(&format!("machine {id} disconnected: {}", error.message()));
    }
}

fn heartbeat(beat: demand_protocol::v1::Heartbeat) -> Heartbeat {
    let bridge_traffic = beat.bridge_traffic.map(|traffic| BridgeTraffic {
        links: traffic.links,
        streams: traffic.streams,
        bytes_sent: traffic.bytes_sent,
        bytes_received: traffic.bytes_received,
    });
    Heartbeat {
        bridge_traffic,
        memory_available_bytes: beat.memory_available_bytes,
        disk_available_bytes: beat.disk_available_bytes,
        load: beat.load,
        cpu: share(beat.cpu),
        processes: beat
            .processes
            .into_iter()
            .take(MAX_PROCESSES)
            .map(|process| ProcessUsage {
                name: process.name.chars().take(MAX_PROCESS_NAME).collect(),
                cpu: share(process.cpu),
                memory_bytes: process.memory_bytes,
                count: process.count,
            })
            .collect(),
    }
}

fn facts(facts: Facts, agent_version: String, watches_preemption: bool) -> MachineFacts {
    let runtime = match facts.runtime() {
        Runtime::Docker => MachineRuntime::Docker,
        Runtime::Podman => MachineRuntime::Podman,
        Runtime::Builtin => MachineRuntime::Builtin,
        Runtime::Unspecified => MachineRuntime::Unknown,
    };
    let beside_panel = !facts.boot_id.is_empty() && demand_protocol::boot_id() == Some(facts.boot_id);
    MachineFacts {
        beside_panel,
        hostname: facts.hostname,
        os: facts.os,
        distribution: facts.distribution,
        kernel: facts.kernel,
        arch: facts.arch,
        cpus: facts.cpus,
        memory_bytes: facts.memory_bytes,
        disk_bytes: facts.disk_bytes,
        runtime,
        agent_version,
        boot_time: i64::try_from(facts.boot_time).unwrap_or_default(),
        watches_preemption,
    }
}

fn status(error: voltrs::Error) -> Status {
    let message = error.message().to_owned();
    match error.status() {
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY => Status::invalid_argument(message),
        StatusCode::UNAUTHORIZED => Status::unauthenticated(message),
        StatusCode::FORBIDDEN => Status::permission_denied(message),
        StatusCode::NOT_FOUND => Status::not_found(message),
        _ => {
            log::error(&format!("agent gateway: {message}"));
            Status::internal("the gateway failed; see its log")
        }
    }
}

/// A CPU share within 0..=1; NaN would poison the history averages, so it reads as idle.
fn share(value: f32) -> f32 {
    if value.is_nan() { 0.0 } else { value.clamp(0.0, 1.0) }
}
