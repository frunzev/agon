use agon_shared::ids::DeviceId;

#[cfg(feature = "server")]
use super::server_replacing::replace_app_server_on;
use crate::devices::shared::{
    DeviceSession, Node, NodeError, approve_revocation,
};
use crate::workspaces::replace_every_key_without;

pub async fn revoke_device(
    node: &Node,
    session: &DeviceSession,
    device_id: &DeviceId,
) -> Result<(), NodeError> {
    let record = session.trusted_devices.read()?;
    let kept_devices = record.list_kept_devices(device_id);
    let request =
        approve_revocation(&session.identity, device_id, kept_devices);
    #[cfg(feature = "server")]
    replace_app_server_on(node, &session.identity, device_id)?;
    let session = node.open_session()?;
    session.client().revoke_device(device_id, &request).await?;
    session.trusted_devices.revoke_here(device_id)?;
    node.leave_removed_servers()?;

    let workspace_ids = session.keyring.workspace_ids();
    replace_every_key_without(node, workspace_ids, device_id).await?;
    Ok(())
}
