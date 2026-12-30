use std::sync::Arc;
use std::time::Duration;

use chrono::Utc;
use tokio::runtime::Runtime;
use tokio::task::JoinHandle;

use super::PeerSide;
use crate::devices::shared::{
    Node, NodeError, PublishPeerAddressRequest, sign_peer_address,
};

const ANNOUNCE_CHECK_INTERVAL: Duration = Duration::from_secs(1);

pub fn start_announcer(
    runtime: &Runtime,
    node: Arc<Node>,
    peer_side: Arc<PeerSide>,
) -> JoinHandle<()> {
    runtime.spawn(async move {
        let mut timer = tokio::time::interval(ANNOUNCE_CHECK_INTERVAL);
        loop {
            timer.tick().await;
            announce_when_changed(&node, &peer_side).await;
        }
    })
}

async fn announce_when_changed(node: &Node, peer_side: &PeerSide) {
    node.settle_server_group().await;
    let address = peer_side.current_address();
    let session = match node.open_session() {
        Ok(session) => session,
        Err(NodeError::NoAccount | NodeError::NoAppServer) => return,
        Err(problem) => {
            peer_side.record_problem(&problem);
            return;
        }
    };
    if peer_side.is_published(&address, &session.identity.device_id()) {
        return;
    }

    let signed_address =
        sign_peer_address(&session.identity, &address, Utc::now());
    let request = PublishPeerAddressRequest {
        address: signed_address,
        machine_fingerprint: node.machine_fingerprint(),
    };
    match session.client().publish_peer_address(&request).await {
        Ok(()) => {
            peer_side.record_published(address, session.identity.device_id());
        }
        Err(problem) => peer_side.record_problem(&problem),
    }
}
