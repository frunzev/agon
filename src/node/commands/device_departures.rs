use orchestration_core::identifiers::{DeviceId, WorkspaceId};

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

    let mut key_changes = Ok(());
    for workspace_id in session.keyring.workspace_ids() {
        let change = node.replace_key_without(workspace_id, device_id).await;
        key_changes = key_changes.and(change);
    }
    key_changes
}

pub(super) async fn take_out_of_workspace(
    node: &Node,
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Result<(), NodeError> {
    session
        .client()
        .remove_workspace_device(workspace_id, device_id)
        .await?;
    if *device_id == session.identity.device_id() {
        node.refresh_saved_account(session).await?;
        return Ok(());
    }
    node.replace_key_without(workspace_id, device_id).await
}
