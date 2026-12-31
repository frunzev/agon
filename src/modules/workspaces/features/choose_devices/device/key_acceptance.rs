use std::collections::BTreeSet;
use std::mem;

use agon_shared::encryption::{
    DeviceIdentity, WorkspaceKeyChain, device_id_for,
};
use agon_shared::ids::WorkspaceId;

use crate::workspaces::shared::{
    AccountWorkspaces, DeviceProblem, KeyHandover, KeyTrust,
    SealedWorkspaceKey, TrustedSenders, open_key_chain, verify_key_handover,
};

pub fn accept_workspaces_of_proven_device(
    trust: &impl KeyTrust,
    identity: &DeviceIdentity,
    known_keys: &[SealedWorkspaceKey],
    mut offered: AccountWorkspaces,
) -> Result<AccountWorkspaces, DeviceProblem> {
    let senders = trust.read_trusted_senders()?;
    let mut accepted_keys: Vec<SealedWorkspaceKey> = Vec::new();
    for offered_key in mem::take(&mut offered.sealed_keys) {
        let known = known_keys
            .iter()
            .find(|known| known.workspace_id == offered_key.workspace_id);
        let is_accepted = open_trusted_offer(identity, &senders, &offered_key)
            .is_some_and(|chain| continues_known(identity, &chain, known));
        if is_accepted {
            accepted_keys.push(offered_key);
        } else if let Some(known) = known {
            accepted_keys.push(known.clone());
        }
    }
    trust.remember_keys(&accepted_keys)?;
    offered.sealed_keys = accepted_keys;
    Ok(keep_opened_workspaces(offered))
}

fn open_trusted_offer(
    identity: &DeviceIdentity,
    senders: &impl TrustedSenders,
    offered: &SealedWorkspaceKey,
) -> Option<WorkspaceKeyChain> {
    let own = identity.public_identity();
    let sender_key = &offered.sender_signing_public_key;
    let is_from_trusted = *sender_key == own.signing_public_key
        || senders.is_trusted_client(&device_id_for(sender_key));
    let is_outdated =
        senders.is_outdated_key(offered.workspace_id, offered.generation);
    if !is_from_trusted || is_outdated {
        return None;
    }
    let handover = KeyHandover {
        workspace_id: offered.workspace_id,
        generation: offered.generation,
        recipient_sealing_key: &own.sealing_public_key,
        sealed_key: &offered.sealed_key,
    };
    verify_key_handover(sender_key, &handover, &offered.signature).ok()?;
    open_key_chain(identity, offered).ok()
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

fn keep_opened_workspaces(
    mut account: AccountWorkspaces,
) -> AccountWorkspaces {
    let opened: BTreeSet<WorkspaceId> = account
        .sealed_keys
        .iter()
        .map(|key| key.workspace_id)
        .collect();
    let device = &mut account.device;
    device.workspaces.retain(|id| opened.contains(id));
    device.workspace_proofs.retain(|id, _| opened.contains(id));
    account
        .workspaces
        .retain(|workspace| opened.contains(&workspace.id));
    account.needing_new_key.retain(|id| opened.contains(id));
    account
}
