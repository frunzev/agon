use agon_shared::encryption::ENDPOINT_PUBLIC_KEY_LENGTH;
use orchestration_core::device::Device;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::peer_link::PeerLink;
use orchestration_security::peer_addresses::verify_peer_address;

use crate::link_point::LinkPoint;
use crate::node_error::NodeError;

pub fn trusted_peer_address(
    device: &Device,
) -> Result<&PeerAddress, NodeError> {
    let untrusted = || NodeError::UntrustedPeerAddress(device.id.0.clone());
    let signed_address = device.peer_address.as_ref().ok_or_else(untrusted)?;
    if device.revoked || signed_address.device_id != device.id {
        return Err(untrusted());
    }
    verify_peer_address(signed_address, &device.signing_public_key)
        .map_err(|_| untrusted())?;
    Ok(&signed_address.address)
}

#[must_use]
pub fn find_devices_with_peer_key<'devices>(
    devices: &'devices [Device],
    endpoint_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
) -> Vec<&'devices Device> {
    let mut claimants = Vec::new();
    for device in devices {
        if has_peer_key(device, endpoint_key) {
            claimants.push(device);
        }
    }
    claimants
}

fn has_peer_key(
    device: &Device,
    endpoint_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
) -> bool {
    trusted_peer_address(device)
        .is_ok_and(|address| &address.endpoint_public_key == endpoint_key)
}

pub async fn open_checked_link(
    link_point: &LinkPoint,
    callee: &Device,
) -> Result<PeerLink, NodeError> {
    let address = trusted_peer_address(callee)?;
    let link = link_point.call_device(address).await?;
    let remote_key = link.sender.remote_public_key();
    let is_callee = remote_key == address.endpoint_public_key;
    is_callee.then_some(link).ok_or(NodeError::UntrustedPeer)
}
