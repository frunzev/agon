use agon_shared::encryption::{
    DeviceIdentity, PublicIdentity, SecurityError, WorkspaceKeyChain,
    encode_canonical_message, verify_signature,
};
use agon_shared::ids::{DeviceId, WorkspaceId};

use super::device_keyring::seal_workspace_key;
use super::device_memberships::prove_membership;
use super::device_neighbours::WorkspaceDevice;
use super::device_problem::DeviceProblem;
use super::sealed_workspace_key::SealedWorkspaceKey;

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

#[derive(Clone, Copy, Debug)]
pub struct KeyRecipient<'recipient> {
    pub device_id: &'recipient DeviceId,
    pub sealing_public_key: &'recipient [u8],
}

impl<'recipient> From<&'recipient PublicIdentity>
    for KeyRecipient<'recipient>
{
    fn from(identity: &'recipient PublicIdentity) -> Self {
        Self {
            device_id: &identity.device_id,
            sealing_public_key: &identity.sealing_public_key,
        }
    }
}

impl<'recipient> From<&'recipient WorkspaceDevice>
    for KeyRecipient<'recipient>
{
    fn from(device: &'recipient WorkspaceDevice) -> Self {
        Self {
            device_id: &device.id,
            sealing_public_key: &device.sealing_public_key,
        }
    }
}

pub fn hand_over_new_key(
    owner: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> Result<SealedWorkspaceKey, DeviceProblem> {
    let first_key = WorkspaceKeyChain::begin()?;
    let public_identity = owner.public_identity();
    let recipient = KeyRecipient::from(&public_identity);
    hand_over_key(owner, recipient, workspace_id, &first_key)
}

pub fn hand_over_key(
    sender: &DeviceIdentity,
    recipient: KeyRecipient<'_>,
    workspace_id: WorkspaceId,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, DeviceProblem> {
    let sealed_key = seal_workspace_key(recipient.sealing_public_key, chain)?;
    let generation = chain.generation();
    let handover = KeyHandover {
        workspace_id,
        generation,
        recipient_sealing_key: recipient.sealing_public_key,
        sealed_key: &sealed_key,
    };
    let signature = sign_key_handover(sender, &handover);
    let membership_proof =
        prove_membership(chain.current(), workspace_id, recipient.device_id)?;
    Ok(SealedWorkspaceKey {
        workspace_id,
        generation,
        sealed_key,
        sender_signing_public_key: sender.public_identity().signing_public_key,
        signature,
        membership_proof,
    })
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
