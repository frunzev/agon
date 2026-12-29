use orchestration_core::identifiers::WorkspaceId;

use crate::canonical_message::encode_canonical_message;
use crate::error::SecurityError;
use crate::identity::{DeviceIdentity, verify_signature};

const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";
const LATER_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/2";
const FIRST_GENERATION: u64 = 0;

#[derive(Clone, Copy, Debug)]
pub struct KeyHandover<'handover> {
    pub workspace_id: WorkspaceId,
    pub generation: u64,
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
    let workspace_id = handover.workspace_id.0.as_bytes();
    let recipient_key = handover.recipient_sealing_key;
    if handover.generation == FIRST_GENERATION {
        return encode_canonical_message(
            FIRST_KEY_DOMAIN,
            &[workspace_id, recipient_key, handover.sealed_key],
        );
    }
    encode_canonical_message(
        LATER_KEY_DOMAIN,
        &[
            workspace_id,
            &handover.generation.to_be_bytes(),
            recipient_key,
            handover.sealed_key,
        ],
    )
}
