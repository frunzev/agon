use orchestration_api::accounts::DeviceRegistration;
use orchestration_core::device::Device;
use orchestration_core::device_grant::GrantedDevice;

use crate::node_error::NodeError;

pub fn require_asked_device(
    asked: Option<&DeviceRegistration>,
    approved: &Device,
) -> Result<(), NodeError> {
    let approved_device = GrantedDevice::from(approved);
    if asked.map(GrantedDevice::from) == Some(approved_device) {
        return Ok(());
    }
    Err(NodeError::UnexpectedAnswer(
        "the approved device is not the one that asked to join".to_owned(),
    ))
}
