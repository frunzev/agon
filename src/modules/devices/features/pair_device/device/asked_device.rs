use crate::devices::shared::{
    Device, DeviceRegistration, GrantedDevice, NodeError,
};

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
