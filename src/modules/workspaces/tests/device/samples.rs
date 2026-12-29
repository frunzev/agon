use std::collections::BTreeMap;
use std::fmt::Display;

use agon_shared::encryption::{
    DeviceIdentity, WorkspaceKey, WorkspaceKeyChain,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use agon_workspaces::{
    KeyRecipient, SealedWorkspaceKey, Workspace, WorkspaceDevice,
    WorkspaceKeyring, hand_over_key,
};
use proptest::prelude::*;
use uuid::Uuid;

const KEY_LENGTH: usize = 32;
const LONGEST_TEXT: usize = 60;

pub fn fail(problem: impl Display) -> TestCaseError {
    TestCaseError::fail(problem.to_string())
}

pub fn any_text() -> impl Strategy<Value = String> {
    let any_letters =
        proptest::collection::vec(any::<char>(), 0..LONGEST_TEXT)
            .prop_map(String::from_iter);
    prop_oneof![
        Just(String::new()),
        "[ \t\n\"]{0,4}sealed-v1:[0-9a-f]{0,12}\"?",
        any_letters,
    ]
}

pub fn workspace_number(number: usize) -> WorkspaceId {
    WorkspaceId(Uuid::from_u128(number as u128))
}

pub fn new_identity() -> Result<DeviceIdentity, TestCaseError> {
    DeviceIdentity::generate().map_err(fail)
}

pub fn copy_key(key: &WorkspaceKey) -> Result<WorkspaceKey, TestCaseError> {
    WorkspaceKey::from_bytes(key.to_bytes().as_ref()).map_err(fail)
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

pub fn chains_up_to(
    generation: usize,
) -> Result<Vec<WorkspaceKeyChain>, TestCaseError> {
    let newest_first = chain_at(generation)?.to_bytes();
    let mut chains = Vec::new();
    for reached in 0..=generation {
        let newer_keys = (generation - reached) * KEY_LENGTH;
        let known = WorkspaceKeyChain::from_bytes(&newest_first[newer_keys..]);
        chains.push(known.map_err(fail)?);
    }
    Ok(chains)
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

pub fn keyring_of(
    chosen: &[(WorkspaceId, &WorkspaceKey)],
) -> Result<WorkspaceKeyring, TestCaseError> {
    let mut keys = BTreeMap::new();
    for (workspace_id, key) in chosen {
        keys.insert(*workspace_id, copy_key(key)?);
    }
    Ok(WorkspaceKeyring::from_keys(keys))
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

pub fn describe_workspace(id: WorkspaceId, name: &str) -> Workspace {
    Workspace {
        id,
        name: name.to_owned(),
        app_server_address: String::new(),
        approval_policy: ApprovalPolicy::default(),
        protected_files: ProtectedFiles::default(),
    }
}
