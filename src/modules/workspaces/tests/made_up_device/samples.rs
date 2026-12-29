use std::collections::BTreeMap;
use std::fmt::Display;

use agon_modules::workspaces::{
    KeyRecipient, SealedWorkspaceKey, WorkspaceDevice, hand_over_key,
};
use agon_shared::encryption::{
    DeviceIdentity, WorkspaceKey, WorkspaceKeyChain,
};
use agon_shared::ids::WorkspaceId;
use proptest::prelude::TestCaseError;
use uuid::Uuid;

pub fn fail(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

pub fn workspace_number(number: usize) -> WorkspaceId {
    WorkspaceId(Uuid::from_u128(number as u128))
}

pub fn new_identity() -> Result<DeviceIdentity, TestCaseError> {
    DeviceIdentity::generate().map_err(fail)
}

pub fn chain_at(
    generation: usize,
) -> Result<WorkspaceKeyChain, TestCaseError> {
    let mut chain_bytes = Vec::new();
    for _ in 0..=generation {
        let key = WorkspaceKey::generate().map_err(fail)?;
        chain_bytes.extend_from_slice(key.to_bytes().as_ref());
    }
    WorkspaceKeyChain::from_bytes(&chain_bytes).map_err(fail)
}

pub fn hand_chain(
    sender: &DeviceIdentity,
    recipient: &DeviceIdentity,
    workspace_id: WorkspaceId,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    let public = recipient.public_identity();
    let recipient = KeyRecipient::from(&public);
    hand_over_key(sender, recipient, workspace_id, chain).map_err(fail)
}

pub fn describe_device(identity: &DeviceIdentity) -> WorkspaceDevice {
    let public = identity.public_identity();
    WorkspaceDevice {
        id: public.device_id,
        sealing_public_key: public.sealing_public_key,
        is_client: true,
        is_runner: false,
        is_revoked: false,
        workspaces: Vec::new(),
        workspace_proofs: BTreeMap::new(),
    }
}
