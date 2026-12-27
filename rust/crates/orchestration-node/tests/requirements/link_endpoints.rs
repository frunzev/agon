use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, TerminalRequest, encode_link_message,
};
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::peer_addresses::generate_peer_secret;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, unbounded_channel,
};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::fleet_text::describe;
use crate::link_points::open_point;

pub const LINK_LIMIT: Duration = Duration::from_secs(60);

pub fn open_new_point(runtime: &Handle) -> Result<LinkPoint, String> {
    let secret = generate_peer_secret().map_err(describe)?;
    let _entered = runtime.enter();
    open_point(&secret).map_err(describe)
}

pub fn find_loopback_place(
    address: &PeerAddress,
) -> Result<SocketAddr, String> {
    let mut places = address.direct_addresses.iter();
    let loopback = places.find(|place| place.ip() == Ipv4Addr::LOCALHOST);
    let loopback = loopback.ok_or("the machine has no IPv4 place")?;
    Ok(*loopback)
}

async fn forward_frames(
    link_point: LinkPoint,
    frame_sender: UnboundedSender<Vec<u8>>,
) {
    let Ok(mut link) = link_point.endpoint().accept().await else {
        return;
    };
    while let Ok(Some(frame)) = link.receiver.receive_frame().await {
        if frame_sender.send(frame).is_err() {
            return;
        }
    }
}

pub fn collect_frames(
    runtime: &Handle,
    link_point: LinkPoint,
) -> UnboundedReceiver<Vec<u8>> {
    let (frame_sender, frame_receiver) = unbounded_channel();
    runtime.spawn(forward_frames(link_point, frame_sender));
    frame_receiver
}

pub fn carry_text(text: &str) -> ClientMessage {
    ClientMessage::Terminal {
        request: TerminalRequest::TypeKeys {
            keys: text.to_owned(),
        },
    }
}

pub async fn send_text(link: &mut PeerLink, text: &str) -> Result<(), String> {
    let frame = encode_link_message(&carry_text(text)).map_err(describe)?;
    link.sender.send_frame(&frame).await.map_err(describe)
}

async fn watch_for_link(link_point: LinkPoint, limit: Duration) -> bool {
    let endpoint = link_point.endpoint();
    let accepting = timeout(limit, endpoint.accept()).await;
    matches!(accepting, Ok(Ok(_link)))
}

pub fn spawn_link_watch(
    runtime: &Handle,
    link_point: LinkPoint,
    limit: Duration,
) -> JoinHandle<bool> {
    runtime.spawn(watch_for_link(link_point, limit))
}
