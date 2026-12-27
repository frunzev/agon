use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use sha2::{Digest, Sha256};
use zeroize::Zeroizing;

use crate::canonical_message::encode_canonical_message;
use crate::error::SecurityError;
use crate::sealing::WorkspaceKey;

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
