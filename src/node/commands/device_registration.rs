use chrono::Utc;
use orchestration_api::accounts::DeviceRegistration;
use orchestration_core::device::{DeviceKind, DeviceRole};
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::sign_peer_address;

use crate::node::Node;

#[cfg(any(target_os = "ios", target_os = "android"))]
const THIS_DEVICE_KIND: DeviceKind = DeviceKind::Phone;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
const THIS_DEVICE_KIND: DeviceKind = DeviceKind::Computer;

pub(super) fn register_this_device(
    node: &Node,
    identity: &DeviceIdentity,
    name: String,
    role: DeviceRole,
) -> DeviceRegistration {
    let public_identity = identity.public_identity();
    let peer_address = node.peer_side().ok().map(|peer_side| {
        sign_peer_address(identity, &peer_side.current_address(), Utc::now())
    });
    DeviceRegistration {
        name,
        role,
        kind: THIS_DEVICE_KIND,
        key_kind: node.key_kind(),
        signing_public_key: public_identity.signing_public_key,
        sealing_public_key: public_identity.sealing_public_key,
        machine_fingerprint: node.machine_fingerprint(),
        peer_address,
    }
}
