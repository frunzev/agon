use agon_shared::ids::DeviceId;

use crate::devices::shared::{
    DeviceSession, Node, NodeError, approve_revocation,
};
use crate::workspaces::replace_every_key_without;

pub async fn revoke_device(
    node: &Node,
    session: &DeviceSession,
    device_id: &DeviceId,
) -> Result<(), NodeError> {
    let request = approve_revocation(&session.identity, device_id);
    session.client().revoke_device(device_id, &request).await?;
    session.trusted_devices.remove(device_id)?;
    node.leave_removed_servers()?;

    let workspace_ids = session.keyring.workspace_ids();
    replace_every_key_without(node, workspace_ids, device_id).await?;
    Ok(())
}
