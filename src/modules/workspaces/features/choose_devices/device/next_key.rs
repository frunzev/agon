use agon_shared::ids::{DeviceId, WorkspaceId};

use crate::workspaces::features::choose_devices::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest,
};
use crate::workspaces::shared::{
    DeviceProblem, KeyRecipient, SealedWorkspaceKey, WorkspaceSession,
    hand_over_key, prove_devices,
};

#[derive(Debug)]
pub struct NextKey {
    pub own_key: SealedWorkspaceKey,
    pub request: ChangeWorkspaceKeyRequest,
}

pub async fn prepare_next_key(
    session: &impl WorkspaceSession,
    workspace_id: WorkspaceId,
    departed: Option<&DeviceId>,
) -> Result<NextKey, DeviceProblem> {
    let identity = session.identity();
    let known_chain = session.keyring().chain_for(workspace_id)?;
    let next_chain = known_chain.renew()?;
    let hand_over = |recipient: KeyRecipient<'_>| {
        hand_over_key(identity, recipient, workspace_id, &next_chain)
    };

    let own = identity.public_identity();
    let own_key = hand_over(KeyRecipient::from(&own))?;
    let mut new_keys = vec![AddWorkspaceDeviceRequest {
        device_id: own.device_id.clone(),
        sealed_workspace_key: own_key.clone(),
    }];
    let mut left_out = Vec::new();
    let listed = session.list_devices().await?;
    let proven = prove_devices(session, listed.clone())?;
    for member in listed.iter().map(|device| session.describe(device)) {
        if member.id == own.device_id || !member.is_member(workspace_id) {
            continue;
        }
        let staying = proven.iter().find(|device| {
            device.id == member.id
                && device.is_member(workspace_id)
                && Some(&device.id) != departed
        });
        match staying {
            Some(device) => new_keys.push(AddWorkspaceDeviceRequest {
                device_id: device.id.clone(),
                sealed_workspace_key: hand_over(KeyRecipient::from(device))?,
            }),
            None => left_out.push(member.id),
        }
    }
    Ok(NextKey {
        own_key,
        request: ChangeWorkspaceKeyRequest {
            expected_generation: known_chain.generation(),
            new_keys,
            left_out,
        },
    })
}
