use std::collections::BTreeMap;

use agon_modules::workspaces::{
    WorkspaceKeyring, has_outdated_key, keep_proven_workspaces,
};
use agon_shared::encryption::{
    DeviceIdentity, WorkspaceKey, WorkspaceKeyChain, encode_canonical_message,
};
use agon_shared::ids::WorkspaceId;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, select};
use sha2::{Digest, Sha256};

use crate::made_up_device::{
    chain_at, change_key_often, describe_device, fail, hand_chain,
    new_identity, workspace_number,
};

const MEMBERSHIP_DOMAIN: &str = "agents-orchestration/workspace-membership/1";
const MEMBERSHIP_KEY_DOMAIN: &str =
    "agents-orchestration/workspace-membership-key/1";
const LONGEST_INVENTED: usize = 256;

#[derive(Clone, Copy, Debug)]
enum Content {
    Device,
    Workspace,
    HonestProof,
    AgreedMessage,
}

#[derive(Clone, Debug)]
enum Proof {
    Honest,
    Missing,
    OfAnotherDevice,
    OfAnotherWorkspace,
    WithAnotherKey,
    WithAnEarlierKey,
    Changed(u8),
    Invented(Vec<u8>),
    SealedContent(Content),
}

fn any_proof() -> impl Strategy<Value = Proof> {
    prop_oneof![
        3 => Just(Proof::Honest),
        1 => Just(Proof::Missing),
        1 => Just(Proof::OfAnotherDevice),
        1 => Just(Proof::OfAnotherWorkspace),
        1 => Just(Proof::WithAnotherKey),
        1 => Just(Proof::WithAnEarlierKey),
        1 => (1_u8..=u8::MAX).prop_map(Proof::Changed),
        1 => vec(any::<u8>(), 0..LONGEST_INVENTED).prop_map(Proof::Invented),
        3 => any_content().prop_map(Proof::SealedContent),
    ]
}

fn any_content() -> impl Strategy<Value = Content> {
    select(vec![
        Content::Device,
        Content::Workspace,
        Content::HonestProof,
        Content::AgreedMessage,
    ])
}

fn agreed_message(
    workspace_id: WorkspaceId,
    device: &DeviceIdentity,
) -> Vec<u8> {
    encode_canonical_message(
        MEMBERSHIP_DOMAIN,
        &[workspace_id.0.as_bytes(), device.device_id().0.as_bytes()],
    )
}

fn prove(
    chain: &WorkspaceKeyChain,
    workspace_id: WorkspaceId,
    device: &DeviceIdentity,
) -> Result<Vec<u8>, TestCaseError> {
    let sender = new_identity()?;
    let handed = hand_chain(&sender, device, workspace_id, chain)?;
    Ok(handed.membership_proof)
}

fn write_proof(
    proof: &Proof,
    chains: &[WorkspaceKeyChain],
    workspace_id: WorkspaceId,
    own: &DeviceIdentity,
    place: Index,
) -> Result<Vec<u8>, TestCaseError> {
    let (earlier, current) = (&chains[0], &chains[1]);
    match proof {
        Proof::Honest | Proof::Missing => prove(current, workspace_id, own),
        Proof::OfAnotherDevice => {
            prove(current, workspace_id, &new_identity()?)
        }
        Proof::OfAnotherWorkspace => prove(current, workspace_number(99), own),
        Proof::WithAnotherKey => prove(&chain_at(1)?, workspace_id, own),
        Proof::WithAnEarlierKey => prove(earlier, workspace_id, own),
        Proof::Changed(flipped_bits) => {
            let mut changed = prove(current, workspace_id, own)?;
            let position = place.index(changed.len());
            changed[position] ^= flipped_bits;
            Ok(changed)
        }
        Proof::Invented(bytes) => Ok(bytes.clone()),
        Proof::SealedContent(content) => {
            let shown = match content {
                Content::Device => own.device_id().0.into_bytes(),
                Content::Workspace => workspace_id.0.as_bytes().to_vec(),
                Content::HonestProof => prove(current, workspace_id, own)?,
                Content::AgreedMessage => agreed_message(workspace_id, own),
            };
            current.current().encrypt(&shown).map_err(fail)
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn test_keep_proven_workspaces_property_only_honest_proofs_count(
        memberships in vec((any_proof(), any::<bool>()), 0..5),
        place in any::<Index>(),
    ) {
        let own = new_identity()?;
        let mut listed = describe_device(&own);
        let mut keys = BTreeMap::new();
        let mut proven_workspaces = Vec::new();
        let mut has_unproven_key = false;
        for (number, (proof, is_held)) in memberships.into_iter().enumerate() {
            let workspace_id = workspace_number(number);
            let chains = change_key_often(1)?;
            let written =
                write_proof(&proof, &chains, workspace_id, &own, place)?;
            let is_honest = matches!(proof, Proof::Honest);
            listed.workspaces.push(workspace_id);
            if !matches!(proof, Proof::Missing) {
                listed.workspace_proofs.insert(workspace_id, written);
            }
            if is_held {
                let key_bytes = chains[1].current().to_bytes();
                let key = WorkspaceKey::from_bytes(key_bytes.as_ref());
                keys.insert(workspace_id, key.map_err(fail)?);
                has_unproven_key |= !is_honest;
            }
            if is_held && is_honest {
                proven_workspaces.push(workspace_id);
            }
        }
        let keyring = WorkspaceKeyring::from_keys(keys);

        let kept = keep_proven_workspaces(&keyring, listed.clone());

        prop_assert_eq!(has_outdated_key(&keyring, &listed), has_unproven_key);
        listed.workspaces = proven_workspaces;
        prop_assert_eq!(kept, listed);
    }

    #[test]
    fn test_membership_proof_property_seals_the_agreed_message(
        number in any::<usize>(),
        generation in 0_usize..4,
    ) {
        let own = new_identity()?;
        let id = workspace_number(number);
        let chain = chain_at(generation)?;

        let proof = prove(&chain, id, &own)?;

        let key_message = encode_canonical_message(
            MEMBERSHIP_KEY_DOMAIN,
            &[chain.current().to_bytes().as_ref()],
        );
        let proof_key = WorkspaceKey::from_bytes(&Sha256::digest(key_message))
            .map_err(fail)?;
        let expected = agreed_message(id, &own);
        prop_assert_eq!(proof_key.decrypt(&proof), Ok(expected));
    }
}
