use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use orchestration_api::updates::ChangeTopic;
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::PeerAddress;
use reqwest::StatusCode;
use tokio::time::sleep;

use super::PeerSide;
use crate::link_logging::{DEVICES_NOT_READ, log_link_failure};
use crate::node::Node;
use crate::node_error::NodeError;
use crate::peer_trust::trusted_peer_address;

const RETRY_PAUSE: Duration = Duration::from_secs(1);
const NOTHING_SEEN: u64 = 0;
const MEMBERSHIP_TOPICS: [ChangeTopic; 2] =
    [ChangeTopic::Devices, ChangeTopic::Workspaces];

pub(crate) async fn keep_devices_known(
    node: Arc<Node>,
    peer_side: Arc<PeerSide>,
) {
    let mut seen_sequence = NOTHING_SEEN;
    loop {
        match follow_devices(&node, &peer_side, seen_sequence).await {
            Ok(latest_sequence) => {
                if latest_sequence != seen_sequence {
                    peer_side.watches.note_change();
                }
                seen_sequence = latest_sequence;
            }
            Err(problem) => {
                peer_side.watches.note_change();
                if has_no_devices(&problem) {
                    peer_side.know_devices(BTreeMap::new());
                } else {
                    log_link_failure(DEVICES_NOT_READ, &problem);
                }
                seen_sequence = NOTHING_SEEN;
                sleep(RETRY_PAUSE).await;
            }
        }
    }
}

async fn follow_devices(
    node: &Node,
    peer_side: &PeerSide,
    seen_sequence: u64,
) -> Result<u64, NodeError> {
    if seen_sequence == NOTHING_SEEN {
        node.renew_account().await?;
        node.seal_names_from_before().await;
    }
    let asked = node.ask_with_current_keys(|session| async move {
        let devices = session.list_devices().await?;
        Ok((session, devices))
    });
    let (session, devices) = asked.await?;
    let own_device_id = session.identity.device_id();
    let addresses = list_other_addresses(&devices, &own_device_id);
    peer_side.know_devices(addresses);

    let events = session.client().poll_events(seen_sequence).await?;
    let is_membership_changed = events
        .notifications
        .iter()
        .any(|notification| MEMBERSHIP_TOPICS.contains(&notification.topic));
    if seen_sequence != NOTHING_SEEN && is_membership_changed {
        node.renew_account().await?;
    }
    Ok(events.latest_sequence)
}

fn list_other_addresses(
    devices: &[Device],
    own_device_id: &DeviceId,
) -> BTreeMap<DeviceId, PeerAddress> {
    let mut addresses = BTreeMap::new();
    for device in devices {
        if &device.id == own_device_id {
            continue;
        }
        if let Ok(address) = trusted_peer_address(device) {
            addresses.insert(device.id.clone(), address.clone());
        }
    }
    addresses
}

fn has_no_devices(problem: &NodeError) -> bool {
    matches!(problem, NodeError::NoAccount | NodeError::NoAppServer)
        || problem.is_rejected_with(StatusCode::FORBIDDEN)
        || problem.is_rejected_with(StatusCode::UNAUTHORIZED)
}
