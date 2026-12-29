use agon_shared::encryption::{
    SecurityError, WorkspaceKey, encode_canonical_message,
};
use agon_shared::ids::{DeviceId, WorkspaceId};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use super::device_keyring::WorkspaceKeyring;
use super::device_neighbours::{AccountDevices, OwnKeys, WorkspaceDevice};
use super::device_problem::{DeviceProblem, WorkspaceKeyProblem};

const MEMBERSHIP_DOMAIN: &str = "agents-orchestration/workspace-membership/1";
const MEMBERSHIP_KEY_DOMAIN: &str =
    "agents-orchestration/workspace-membership-key/1";

pub fn prove_membership(
    workspace_key: &WorkspaceKey,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Result<Vec<u8>, SecurityError> {
    let membership = encode_membership(workspace_id, device_id);
    derive_membership_key(workspace_key)?.encrypt(&membership)
}

pub fn verify_membership(
    workspace_key: &WorkspaceKey,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
    proof: &[u8],
) -> Result<(), SecurityError> {
    let proven = derive_membership_key(workspace_key)?.decrypt(proof)?;
    if proven != encode_membership(workspace_id, device_id) {
        return Err(SecurityError::InvalidSignature);
    }
    Ok(())
}

#[must_use]
pub fn is_proven_member(
    keyring: &WorkspaceKeyring,
    device: &WorkspaceDevice,
    workspace_id: WorkspaceId,
) -> bool {
    let Ok(workspace_key) = keyring.key_for(workspace_id) else {
        return false;
    };
    let proof = device.workspace_proofs.get(&workspace_id);
    proof.is_some_and(|proof| {
        verify_membership(workspace_key, workspace_id, &device.id, proof)
            .is_ok()
    })
}

#[must_use]
pub fn keep_proven_workspaces(
    keyring: &WorkspaceKeyring,
    mut device: WorkspaceDevice,
) -> WorkspaceDevice {
    let mut proven_workspaces = Vec::new();
    for workspace_id in &device.workspaces {
        if is_proven_member(keyring, &device, *workspace_id) {
            proven_workspaces.push(*workspace_id);
        }
    }
    device.workspaces = proven_workspaces;
    device
}

#[must_use]
pub fn has_outdated_key(
    keyring: &WorkspaceKeyring,
    own_listing: &WorkspaceDevice,
) -> bool {
    own_listing.workspaces.iter().any(|workspace_id| {
        keyring.chain_for(*workspace_id).is_ok()
            && !is_proven_member(keyring, own_listing, *workspace_id)
    })
}

pub async fn list_proven_devices<Session: AccountDevices + OwnKeys>(
    session: &Session,
) -> Result<Vec<WorkspaceDevice>, DeviceProblem> {
    let listed_devices = session.list_devices().await?;
    let own_device_id = session.identity().device_id();
    let own_listing = listed_devices
        .iter()
        .map(|device| session.describe(device))
        .find(|device| device.id == own_device_id);
    if own_listing.is_some_and(|own| has_outdated_key(session.keyring(), &own))
    {
        return Err(WorkspaceKeyProblem::Outdated.into());
    }
    prove_devices(session, listed_devices)
}

pub fn prove_devices<Session: AccountDevices + OwnKeys>(
    session: &Session,
    listed_devices: Vec<Session::Device>,
) -> Result<Vec<WorkspaceDevice>, DeviceProblem> {
    let mut proven_devices = Vec::new();
    for device in session.keep_proven(listed_devices)? {
        let described = session.describe(&device);
        proven_devices
            .push(keep_proven_workspaces(session.keyring(), described));
    }
    Ok(proven_devices)
}

fn derive_membership_key(
    workspace_key: &WorkspaceKey,
) -> Result<WorkspaceKey, SecurityError> {
    let key_bytes = workspace_key.to_bytes();
    let message = Zeroizing::new(encode_canonical_message(
        MEMBERSHIP_KEY_DOMAIN,
        &[key_bytes.as_ref()],
    ));
    WorkspaceKey::from_bytes(&Sha256::digest(message.as_slice()))
}

fn encode_membership(
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Vec<u8> {
    encode_canonical_message(
        MEMBERSHIP_DOMAIN,
        &[workspace_id.0.as_bytes(), device_id.0.as_bytes()],
    )
}
