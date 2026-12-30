use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use agon_modules::devices::{
    LinkPoint, PeerAddress, PeerLink, generate_peer_secret,
};
use agon_modules::tasks::{
    ClientMessage, TerminalRequest, encode_link_message,
};
use tokio::runtime::Handle;
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, unbounded_channel,
};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::support::error_description::describe;
use crate::support::link_points::open_point;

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
