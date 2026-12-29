use agon_modules::workspaces::replace_every_key_without;
use agon_shared::ids::DeviceId;

use crate::device_trust::approve_revocation;
use crate::node::{DeviceSession, Node};
use crate::node_error::NodeError;

pub(super) async fn revoke_device(
    node: &Node,
    session: &DeviceSession,
    device_id: &DeviceId,
) -> Result<(), NodeError> {
    let request = approve_revocation(&session.identity, device_id);
    session.client().revoke_device(device_id, &request).await?;
    session.trusted_devices.remove(device_id)?;

    let workspace_ids = session.keyring.workspace_ids();
    replace_every_key_without(node, workspace_ids, device_id).await?;
    Ok(())
}
