use chrono::Utc;
use orchestration_api::accounts::ChangeDeviceRoleRequest;
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::DeviceId;

use super::device_commands::find_device;
use crate::device_trust::sign_newer_grant;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;

pub(super) async fn change_device_role(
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
