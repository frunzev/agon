use agon_shared::encryption::DeviceIdentity;
use chrono::Utc;

use crate::devices::shared::{
    DeviceKind, DeviceRegistration, DeviceRole, Node, sign_peer_address,
};

#[cfg(any(target_os = "ios", target_os = "android"))]
const THIS_DEVICE_KIND: DeviceKind = DeviceKind::Phone;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
const THIS_DEVICE_KIND: DeviceKind = DeviceKind::Computer;

pub fn register_this_device(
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
