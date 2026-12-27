use std::collections::BTreeSet;
use std::slice::from_ref;

use orchestration_api::accounts::{AccountView, SealedWorkspaceKey};
use orchestration_core::device::Device;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::workspace::Workspace;
use orchestration_security::identity::{DeviceIdentity, device_id_for};
use orchestration_security::shared_workspace_keys::{
    KeyHandover, verify_key_handover,
};
use orchestration_security::trust_record::TrustRecord;

use super::TrustedDevices;
use crate::content_sealing::WorkspaceKeyring;
use crate::node_error::NodeError;

pub fn accept_account(
    identity: &DeviceIdentity,
    trusted_devices: &TrustedDevices,
    known_keys: &[SealedWorkspaceKey],
    account: AccountView,
) -> Result<AccountView, NodeError> {
    require_own_device(identity, &account.device)?;
    let own_device = trusted_devices
        .keep_proven(vec![account.device])?
        .pop()
        .ok_or(NodeError::NotLetIn)?;
    let record = trusted_devices.read()?;

    let mut accepted_keys: Vec<SealedWorkspaceKey> = Vec::new();
    for offered in account.sealed_workspace_keys {
        let known = known_keys
            .iter()
            .find(|known| known.workspace_id == offered.workspace_id);
        if let Some(known) = known {
            accepted_keys.push(known.clone());
        } else if is_from_trusted_client(identity, &record, &offered) {
            accepted_keys.push(offered);
        }
    }
    Ok(keep_opened_workspaces(
        own_device,
        account.workspaces,
        accepted_keys,
    ))
}

fn require_own_device(
    identity: &DeviceIdentity,
    device: &Device,
) -> Result<(), NodeError> {
    let own = identity.public_identity();
    let is_own_device = device.signing_public_key == own.signing_public_key
        && device.sealing_public_key == own.sealing_public_key;
    if is_own_device {
        return Ok(());
    }
    Err(NodeError::UnexpectedAnswer(
        "the account belongs to another device".to_owned(),
    ))
}

fn is_from_trusted_client(
    identity: &DeviceIdentity,
    record: &TrustRecord,
    offered: &SealedWorkspaceKey,
) -> bool {
    let sender_key = &offered.sender_signing_public_key;
    let own_sealing_key = identity.public_identity().sealing_public_key;
    let handover = KeyHandover {
        workspace_id: offered.workspace_id,
        recipient_sealing_key: &own_sealing_key,
        sealed_key: &offered.sealed_key,
    };
    record.is_trusted_client(&device_id_for(sender_key))
        && verify_key_handover(sender_key, &handover, &offered.signature)
            .is_ok()
        && WorkspaceKeyring::open_sealed_keys(identity, from_ref(offered))
            .is_ok()
}

fn keep_opened_workspaces(
    mut device: Device,
    mut workspaces: Vec<Workspace>,
    accepted_keys: Vec<SealedWorkspaceKey>,
) -> AccountView {
    let opened: BTreeSet<WorkspaceId> =
        accepted_keys.iter().map(|key| key.workspace_id).collect();
    device.workspaces.retain(|id| opened.contains(id));
    device.workspace_proofs.retain(|id, _| opened.contains(id));
    workspaces.retain(|workspace| opened.contains(&workspace.id));
    AccountView {
        device,
        workspaces,
        sealed_workspace_keys: accepted_keys,
    }
}
