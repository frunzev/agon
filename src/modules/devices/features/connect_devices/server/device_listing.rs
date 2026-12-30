use agon_shared::answering::{ServerError, SignedRequest};
use agon_shared::ids::DeviceId;
use axum::Json;
use axum::extract::State;

use crate::devices::shared::{
    Device, SharedServer, list_devices_with_presence,
};

pub async fn list_devices(
    State(server): State<SharedServer>,
    request: SignedRequest,
) -> Result<Json<Vec<Device>>, ServerError> {
    let presence = server.presence_snapshot()?;
    let devices = server
        .read(|state| Ok(list_devices_with_presence(state, &presence)))?;
    let caller_id = &request.caller.device_id;
    let shown_devices = devices
        .into_iter()
        .map(|device| hide_foreign_fingerprint(device, caller_id))
        .collect();
    Ok(Json(shown_devices))
}

fn hide_foreign_fingerprint(device: Device, reader_id: &DeviceId) -> Device {
    if device.id == *reader_id {
        return device;
    }
    Device {
        machine_fingerprint: None,
        ..device
    }
}
