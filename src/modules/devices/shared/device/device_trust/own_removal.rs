use agon_shared::ids::DeviceId;

use crate::devices::shared::Device;

#[must_use]
pub fn ignore_own_removal(
    own_id: &DeviceId,
    listed: Vec<Device>,
) -> Vec<Device> {
    let mut devices = listed;
    for device in &mut devices {
        if &device.id == own_id {
            device.revoked = false;
        }
    }
    devices
}
