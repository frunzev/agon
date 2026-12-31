use agon_shared::ids::WorkspaceId;

use super::commands::send_workspace_key;
use crate::workspaces::features::choose_devices::AddWorkspaceDeviceRequest;
use crate::workspaces::shared::{
    AccountServer, AccountUpdates, DeviceProblem, KeyRecipient, OwnKeys,
    SealedWorkspaceKey, WorkspaceDevice, hand_over_key, is_proven_member,
};

pub async fn catch_up_server(
    desk: &impl AccountUpdates,
    own_device: &WorkspaceDevice,
    keys_there: &[SealedWorkspaceKey],
) -> Result<(), DeviceProblem> {
    let session = desk.open_session()?;
    let keyring = session.keyring();
    let own_key = session.identity().public_identity().signing_public_key;
    let is_unconfirmed = |workspace_id: WorkspaceId| {
        let held = keyring.chain_for(workspace_id);
        keys_there.iter().any(|stored| {
            stored.workspace_id == workspace_id
                && stored.sender_signing_public_key != own_key
                && held
                    .as_ref()
                    .is_ok_and(|chain| chain.generation() == stored.generation)
        })
    };
    let outdated_there: Vec<WorkspaceId> = keyring
        .workspace_ids()
        .filter(|workspace_id| {
            !is_proven_member(keyring, own_device, *workspace_id)
                || is_unconfirmed(*workspace_id)
        })
        .collect();
    renew_own_workspace_keys(&session, &outdated_there).await
}

pub async fn renew_own_workspace_keys(
    session: &(impl AccountServer + OwnKeys),
    workspace_ids: &[WorkspaceId],
) -> Result<(), DeviceProblem> {
    let identity = session.identity();
    let own = identity.public_identity();
    let mut renewals = Ok(());
    for workspace_id in workspace_ids.iter().copied() {
        let Ok(chain) = session.keyring().chain_for(workspace_id) else {
            continue;
        };
        let recipient = KeyRecipient::from(&own);
        let request = AddWorkspaceDeviceRequest {
            device_id: own.device_id.clone(),
            sealed_workspace_key: hand_over_key(
                identity,
                recipient,
                workspace_id,
                chain,
            )?,
        };
        let renewal = send_workspace_key(session, workspace_id, &request);
        renewals = renewals.and(renewal.await);
    }
    renewals
}
