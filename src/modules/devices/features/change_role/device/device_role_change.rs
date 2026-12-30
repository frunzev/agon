use agon_shared::ids::DeviceId;
use chrono::Utc;

use crate::devices::shared::{
    ChangeDeviceRoleRequest, Device, DeviceRole, DeviceSession, Node,
    NodeError, find_device, sign_newer_grant,
};

pub async fn change_device_role(
    node: &Node,
    session: &DeviceSession,
    device_id: &DeviceId,
    role: DeviceRole,
) -> Result<(), NodeError> {
    let devices = session.list_devices().await?;
    let changed_device = Device {
        role,
        ..find_device(&devices, device_id)?.clone()
    };
    let grant =
        sign_newer_grant(&session.identity, &changed_device, Utc::now());
    let request = ChangeDeviceRoleRequest { role, grant };
    session
        .client()
        .change_device_role(device_id, &request)
        .await?;
    if *device_id == session.identity.device_id() {
        node.refresh_saved_account(session).await?;
    }
    Ok(())
}
