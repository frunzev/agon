use std::collections::BTreeSet;
use std::mem;

use orchestration_api::accounts::{AccountView, SealedWorkspaceKey};
use orchestration_core::device::Device;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::identity::{DeviceIdentity, device_id_for};
use orchestration_security::sealing::WorkspaceKeyChain;
use orchestration_security::shared_workspace_keys::{
    KeyHandover, verify_key_handover,
};
use orchestration_security::trust_record::TrustRecord;

use super::TrustedDevices;
use crate::content_sealing::open_key_chain;
use crate::node_error::NodeError;

pub fn accept_account(
    identity: &DeviceIdentity,
    trusted_devices: &TrustedDevices,
    known_keys: &[SealedWorkspaceKey],
    mut account: AccountView,
) -> Result<AccountView, NodeError> {
    require_own_device(identity, &account.device)?;
    account.device = trusted_devices
        .keep_proven(vec![account.device])?
        .pop()
        .ok_or(NodeError::NotLetIn)?;
    let record = trusted_devices.read()?;

    let mut accepted_keys: Vec<SealedWorkspaceKey> = Vec::new();
    for offered in mem::take(&mut account.sealed_workspace_keys) {
        let known = known_keys
            .iter()
            .find(|known| known.workspace_id == offered.workspace_id);
        let offered_chain =
            open_trusted_offer(identity, &record, &offered).ok();
        let is_accepted = offered_chain
            .is_some_and(|chain| continues_known(identity, &chain, known));
        if is_accepted {
            accepted_keys.push(offered);
        } else if let Some(known) = known {
            accepted_keys.push(known.clone());
        }
    }
    trusted_devices.remember_keys(&accepted_keys)?;
    account.sealed_workspace_keys = accepted_keys;
    Ok(keep_opened_workspaces(account))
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

fn open_trusted_offer(
    identity: &DeviceIdentity,
    record: &TrustRecord,
    offered: &SealedWorkspaceKey,
) -> Result<WorkspaceKeyChain, NodeError> {
    let sender_key = &offered.sender_signing_public_key;
    let is_from_client = record.is_trusted_client(&device_id_for(sender_key));
    let is_outdated =
        record.is_outdated_key(offered.workspace_id, offered.generation);
    if !is_from_client || is_outdated {
        return Err(NodeError::NotLetIn);
    }
    let own_sealing_key = identity.public_identity().sealing_public_key;
    let handover = KeyHandover {
        workspace_id: offered.workspace_id,
        generation: offered.generation,
        recipient_sealing_key: &own_sealing_key,
        sealed_key: &offered.sealed_key,
    };
    verify_key_handover(sender_key, &handover, &offered.signature)?;
    open_key_chain(identity, offered)
}

fn continues_known(
    identity: &DeviceIdentity,
    offered_chain: &WorkspaceKeyChain,
    known: Option<&SealedWorkspaceKey>,
) -> bool {
    let Some(known) = known else {
        return true;
    };
    offered_chain.generation() > known.generation
        && open_key_chain(identity, known)
            .is_ok_and(|known_chain| offered_chain.continues(&known_chain))
}

fn keep_opened_workspaces(mut account: AccountView) -> AccountView {
    let opened: BTreeSet<WorkspaceId> = account
        .sealed_workspace_keys
        .iter()
        .map(|key| key.workspace_id)
        .collect();
    let device = &mut account.device;
    device.workspaces.retain(|id| opened.contains(id));
    device.workspace_proofs.retain(|id, _| opened.contains(id));
    account
        .workspaces
        .retain(|workspace| opened.contains(&workspace.id));
    account
        .workspaces_needing_new_key
        .retain(|id| opened.contains(id));
    account
}
