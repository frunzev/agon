use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::device::Device;
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_security::identity::{DeviceIdentity, PublicIdentity};
use orchestration_security::sealing::WorkspaceKeyChain;
use orchestration_security::shared_workspace_keys::{
    KeyHandover, sign_key_handover,
};
use orchestration_security::workspace_memberships::prove_membership;

use super::workspace_keyring::seal_workspace_key;
use crate::node_error::NodeError;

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

impl<'recipient> From<&'recipient Device> for KeyRecipient<'recipient> {
    fn from(device: &'recipient Device) -> Self {
        Self {
            device_id: &device.id,
            sealing_public_key: &device.sealing_public_key,
        }
    }
}

pub fn hand_over_new_key(
    owner: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> Result<SealedWorkspaceKey, NodeError> {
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
) -> Result<SealedWorkspaceKey, NodeError> {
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
