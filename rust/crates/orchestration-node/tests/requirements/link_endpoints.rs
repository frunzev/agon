use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use iroh::endpoint::{Connection, presets};
use iroh::{Endpoint, RelayMode, SecretKey};
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::live_link_messages::{
    ClientMessage, encode_link_message,
};
use orchestration_p2p::peer_configuration::{
    PeerConfiguration, RelayChoice, SECRET_KEY_LENGTH,
};
use orchestration_p2p::peer_endpoint::{
    APPLICATION_PROTOCOL_NAME, PeerEndpoint,
};
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::pairing::generate_pairing_nonce;
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, unbounded_channel,
};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::fleet_text::describe;

pub const LINK_LIMIT: Duration = Duration::from_secs(60);
const ATTEMPT_LIMIT: Duration = Duration::from_secs(10);

pub type EndpointSecret = [u8; SECRET_KEY_LENGTH];

pub fn draw_endpoint_secret() -> Result<EndpointSecret, String> {
    let drawn = generate_pairing_nonce().map_err(describe)?;
    drawn
        .try_into()
        .map_err(|_| "the drawn secret has the wrong length".to_owned())
}

pub fn describe_public_key(secret: &EndpointSecret) -> [u8; 32] {
    *SecretKey::from_bytes(secret).public().as_bytes()
}

pub async fn bind_peer_endpoint(
    secret_key: EndpointSecret,
    relay: RelayChoice,
) -> Result<PeerEndpoint, String> {
    let configuration = PeerConfiguration { secret_key, relay };
    PeerEndpoint::bind(configuration).await.map_err(describe)
}

pub fn find_loopback_address(
    endpoint: &PeerEndpoint,
) -> Result<SocketAddr, String> {
    let address = endpoint.peer_address();
    let ipv4 = address
        .direct_addresses
        .iter()
        .find(|direct| direct.is_ipv4());
    let port = ipv4.ok_or("the endpoint has no IPv4 address")?.port();
    Ok(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
}

pub fn address_at(
    endpoint_public_key: [u8; 32],
    direct_address: SocketAddr,
) -> PeerAddress {
    PeerAddress {
        endpoint_public_key,
        direct_addresses: vec![direct_address],
        relay_url: None,
    }
}

pub async fn bind_relay_only_endpoint(
    secret: &EndpointSecret,
) -> Result<(Endpoint, PeerAddress), String> {
    let endpoint = Endpoint::builder(presets::Minimal)
        .secret_key(SecretKey::from_bytes(secret))
        .alpns(vec![APPLICATION_PROTOCOL_NAME.to_vec()])
        .relay_mode(RelayMode::Default)
        .clear_ip_transports()
        .bind()
        .await
        .map_err(describe)?;
    timeout(LINK_LIMIT, endpoint.online())
        .await
        .map_err(describe)?;
    let bound_address = endpoint.addr();
    let relay_url = bound_address.relay_urls().next().map(ToString::to_string);
    let address = PeerAddress {
        endpoint_public_key: *bound_address.id.as_bytes(),
        direct_addresses: Vec::new(),
        relay_url,
    };
    Ok((endpoint, address))
}

pub async fn accept_raw_connection(
    endpoint: Endpoint,
) -> Result<(Endpoint, Connection), String> {
    let incoming = endpoint.accept().await.ok_or("the endpoint closed")?;
    let connection = incoming.await.map_err(describe)?;
    Ok((endpoint, connection))
}

async fn connect_with_retries(
    endpoint: &PeerEndpoint,
    address: &PeerAddress,
) -> Result<PeerLink, String> {
    loop {
        let connecting = endpoint.connect(address);
        if let Ok(connected) = timeout(ATTEMPT_LIMIT, connecting).await {
            return connected.map_err(describe);
        }
    }
}

pub async fn connect_within_limit(
    endpoint: &PeerEndpoint,
    address: &PeerAddress,
) -> Result<PeerLink, String> {
    let connecting = connect_with_retries(endpoint, address);
    timeout(LINK_LIMIT, connecting).await.map_err(describe)?
}

async fn forward_frames(
    endpoint: Arc<PeerEndpoint>,
    frame_sender: UnboundedSender<Vec<u8>>,
) {
    let Ok(mut link) = endpoint.accept().await else {
        return;
    };
    while let Ok(Some(frame)) = link.receiver.receive_frame().await {
        if frame_sender.send(frame).is_err() {
            return;
        }
    }
}

pub fn collect_frames(
    endpoint: Arc<PeerEndpoint>,
) -> UnboundedReceiver<Vec<u8>> {
    let (frame_sender, frame_receiver) = unbounded_channel();
    tokio::spawn(forward_frames(endpoint, frame_sender));
    frame_receiver
}

pub async fn send_chat(link: &mut PeerLink, text: &str) -> Result<(), String> {
    let chat = ClientMessage::Chat {
        text: text.to_owned(),
    };
    let frame = encode_link_message(&chat).map_err(describe)?;
    link.sender.send_frame(&frame).await.map_err(describe)
}

async fn watch_for_link(endpoint: Arc<PeerEndpoint>) -> bool {
    let accepting = timeout(LINK_LIMIT, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

pub fn spawn_link_watch(endpoint: Arc<PeerEndpoint>) -> JoinHandle<bool> {
    tokio::spawn(watch_for_link(endpoint))
}
