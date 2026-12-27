use orchestration_core::identifiers::WorkspaceId;

use crate::canonical_message::encode_canonical_message;
use crate::error::SecurityError;
use crate::identity::{DeviceIdentity, verify_signature};

const HANDOVER_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";

#[derive(Clone, Copy, Debug)]
pub struct KeyHandover<'handover> {
    pub workspace_id: WorkspaceId,
    pub recipient_sealing_key: &'handover [u8],
    pub sealed_key: &'handover [u8],
}

#[must_use]
pub fn sign_key_handover(
    sender: &DeviceIdentity,
    handover: &KeyHandover<'_>,
) -> Vec<u8> {
    sender.sign(&encode_handover(handover))
}

pub fn verify_key_handover(
    sender_signing_key: &[u8],
    handover: &KeyHandover<'_>,
    signature: &[u8],
) -> Result<(), SecurityError> {
    verify_signature(sender_signing_key, &encode_handover(handover), signature)
}

fn encode_handover(handover: &KeyHandover<'_>) -> Vec<u8> {
    encode_canonical_message(
        HANDOVER_DOMAIN,
        &[
            handover.workspace_id.0.as_bytes(),
            handover.recipient_sealing_key,
            handover.sealed_key,
        ],
    )
}
