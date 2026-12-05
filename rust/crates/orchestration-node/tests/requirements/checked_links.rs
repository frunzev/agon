use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use orchestration_core::device::{Device, RunnerLink};
use orchestration_core::identifiers::DeviceId;
use orchestration_node::peer_trust::{
    find_devices_with_peer_key, open_checked_link,
};
use orchestration_p2p::peer_address::add_same_machine_addresses;
use orchestration_p2p::peer_configuration::RelayChoice;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::PeerLink;
use tokio::time::timeout;

use crate::fleet_text::describe;
use crate::link_endpoints::{
    LINK_LIMIT, bind_peer_endpoint, connect_within_limit, draw_endpoint_secret,
};
use crate::paired_machines::PairedMachine;

const DATA_FRAME: &[u8] = b"what the agent did";
const QUIET_PERIOD: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkEvent {
    DialerCheckedAnswerer,
    DialerSentData,
    AnswererCheckedDialer,
    AnswererReadData,
}

type EventLog = Arc<Mutex<Vec<LinkEvent>>>;

#[derive(Debug)]
pub struct LinkChecks {
    pub link_kind: RunnerLink,
    pub reached_key: [u8; 32],
    pub identified_dialers: Vec<DeviceId>,
    pub events: Vec<LinkEvent>,
}

#[derive(Debug)]
pub struct CheckedConnection {
    pub dialer_name: String,
    pub answerer_name: String,
    pub checks: LinkChecks,
}

#[derive(Debug)]
pub struct ImpostorProbe {
    pub identified_dialers: Vec<DeviceId>,
    pub has_heard_data: bool,
    pub events: Vec<LinkEvent>,
}

#[derive(Debug)]
pub struct AttackerProbe {
    pub refusal: Option<String>,
    pub is_attacker_reached: bool,
}

fn record(events: &EventLog, event: LinkEvent) {
    let mut recorded = events.lock().unwrap_or_else(PoisonError::into_inner);
    recorded.push(event);
}

fn read_events(events: &EventLog) -> Vec<LinkEvent> {
    let recorded = events.lock().unwrap_or_else(PoisonError::into_inner);
    recorded.clone()
}

async fn answer_checked(
    endpoint: Arc<PeerEndpoint>,
    devices: Vec<Device>,
    events: EventLog,
) -> Result<Vec<DeviceId>, String> {
    let accepting = timeout(LINK_LIMIT, endpoint.accept()).await;
    let mut link = accepting.map_err(describe)?.map_err(describe)?;
    let dialer_key = link.sender.remote_public_key();
    let mut dialer_ids = Vec::new();
    for dialer in find_devices_with_peer_key(&devices, &dialer_key) {
        dialer_ids.push(dialer.id.clone());
    }
    if dialer_ids.is_empty() {
        return Ok(dialer_ids);
    }

    record(&events, LinkEvent::AnswererCheckedDialer);
    let receiving = timeout(LINK_LIMIT, link.receiver.receive_frame());
    let received = receiving.await.map_err(describe)?.map_err(describe)?;
    if received.as_deref() == Some(DATA_FRAME) {
        record(&events, LinkEvent::AnswererReadData);
    }
    Ok(dialer_ids)
}

async fn open_within_limit(
    endpoint: &PeerEndpoint,
    answerer: &Device,
) -> Result<PeerLink, String> {
    let opening = timeout(LINK_LIMIT, open_checked_link(endpoint, answerer));
    opening.await.map_err(describe)?.map_err(describe)
}

pub async fn check_link(
    dialer_endpoint: &PeerEndpoint,
    answerer: &PairedMachine,
    devices: Vec<Device>,
) -> Result<LinkChecks, String> {
    let events = EventLog::default();
    let answerer_endpoint = Arc::clone(&answerer.endpoint);
    let answering = answer_checked(answerer_endpoint, devices, events.clone());
    let answering = tokio::spawn(answering);
    let opened = open_within_limit(dialer_endpoint, &answerer.device).await;
    let mut link = match opened {
        Ok(link) => link,
        Err(refusal) => {
            answering.abort();
            return Err(refusal);
        }
    };

    record(&events, LinkEvent::DialerCheckedAnswerer);
    link.sender.send_frame(DATA_FRAME).await.map_err(describe)?;
    record(&events, LinkEvent::DialerSentData);
    let identified_dialers = answering.await.map_err(describe)??;
    Ok(LinkChecks {
        link_kind: link.sender.link_kind(),
        reached_key: link.sender.remote_public_key(),
        identified_dialers,
        events: read_events(&events),
    })
}

pub async fn probe_impostor_dialer(
    answerer: &PairedMachine,
    devices: Vec<Device>,
) -> Result<ImpostorProbe, String> {
    let events = EventLog::default();
    let impostor_secret = draw_endpoint_secret()?;
    let impostor =
        bind_peer_endpoint(impostor_secret, RelayChoice::Disabled).await?;
    let answerer_address =
        add_same_machine_addresses(answerer.endpoint.peer_address());
    let answerer_endpoint = Arc::clone(&answerer.endpoint);
    let answering = answer_checked(answerer_endpoint, devices, events.clone());
    let answering = tokio::spawn(answering);

    let mut link = connect_within_limit(&impostor, &answerer_address).await?;
    let _impostor_send_outcome = link.sender.send_frame(DATA_FRAME).await;
    let identified_dialers = answering.await.map_err(describe)??;
    let hearing = timeout(QUIET_PERIOD, link.receiver.receive_frame()).await;
    Ok(ImpostorProbe {
        identified_dialers,
        has_heard_data: matches!(hearing, Ok(Ok(Some(_frame)))),
        events: read_events(&events),
    })
}

async fn watch_for_any_link(endpoint: Arc<PeerEndpoint>) -> bool {
    let accepting = timeout(QUIET_PERIOD, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

pub async fn probe_swapped_answerer(
    dialer_endpoint: &PeerEndpoint,
    answerer: &PairedMachine,
) -> Result<AttackerProbe, String> {
    let attacker_secret = draw_endpoint_secret()?;
    let attacker =
        bind_peer_endpoint(attacker_secret, RelayChoice::Disabled).await?;
    let attacker = Arc::new(attacker);
    let mut swapped = answerer.device.clone();
    let signed_address = swapped.peer_address.as_mut();
    let signed_address = signed_address.ok_or("the answerer signed no key")?;
    signed_address.address =
        add_same_machine_addresses(attacker.peer_address());

    let watching = tokio::spawn(watch_for_any_link(attacker));
    let opened = open_within_limit(dialer_endpoint, &swapped).await;
    let is_attacker_reached = watching.await.map_err(describe)?;
    Ok(AttackerProbe {
        refusal: opened.err(),
        is_attacker_reached,
    })
}
