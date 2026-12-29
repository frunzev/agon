use agon_shared::encryption::WorkspaceKey;
use agon_workspaces::{
    has_outdated_key, is_proven_member, keep_proven_workspaces,
    prove_membership,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::samples::{
    describe_device, fail, keyring_of, new_identity, workspace_number,
};

#[derive(Clone, Copy, Debug)]
enum Proof {
    Honest,
    Missing,
    OfAnotherDevice,
    OfAnotherWorkspace,
    WithAnotherKey,
    Changed(u8),
}

fn any_proof() -> impl Strategy<Value = Proof> {
    prop_oneof![
        3 => Just(Proof::Honest),
        1 => Just(Proof::Missing),
        1 => Just(Proof::OfAnotherDevice),
        1 => Just(Proof::OfAnotherWorkspace),
        1 => Just(Proof::WithAnotherKey),
        1 => (1_u8..=u8::MAX).prop_map(Proof::Changed),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn test_keep_proven_workspaces_property_only_honest_proofs_count(
        memberships in vec((any_proof(), any::<bool>()), 0..5),
        place in any::<Index>(),
    ) {
        let (own, other) = (new_identity()?, new_identity()?);
        let mut listed = describe_device(&own);
        let mut keys = Vec::new();
        for (number, (proof, is_held)) in memberships.iter().enumerate() {
            let workspace_id = workspace_number(number);
            let key = WorkspaceKey::generate().map_err(fail)?;
            let other_key = WorkspaceKey::generate().map_err(fail)?;
            let own_id = own.device_id();
            let written = match proof {
                Proof::OfAnotherDevice => {
                    prove_membership(&key, workspace_id, &other.device_id())
                }
                Proof::OfAnotherWorkspace => {
                    prove_membership(&key, workspace_number(99), &own_id)
                }
                Proof::WithAnotherKey => {
                    prove_membership(&other_key, workspace_id, &own_id)
                }
                _ => prove_membership(&key, workspace_id, &own_id),
            };
            let mut written = written.map_err(fail)?;
            if let Proof::Changed(flipped_bits) = proof {
                let position = place.index(written.len());
                written[position] ^= flipped_bits;
            }
            listed.workspaces.push(workspace_id);
            if !matches!(proof, Proof::Missing) {
                listed.workspace_proofs.insert(workspace_id, written);
            }
            if *is_held {
                keys.push((workspace_id, key));
            }
        }
        let borrowed: Vec<_> =
            keys.iter().map(|(id, key)| (*id, key)).collect();
        let keyring = keyring_of(&borrowed)?;

        let kept = keep_proven_workspaces(&keyring, listed.clone());

        let mut expected = listed.clone();
        expected.workspaces.clear();
        let mut has_unproven_key = false;
        for (number, (proof, is_held)) in memberships.iter().enumerate() {
            let workspace_id = workspace_number(number);
            let is_honest = matches!(proof, Proof::Honest);
            let is_proven = is_honest && *is_held;
            has_unproven_key |= *is_held && !is_honest;
            prop_assert_eq!(
                is_proven_member(&keyring, &listed, workspace_id), is_proven
            );
            if is_proven {
                expected.workspaces.push(workspace_id);
            }
        }
        prop_assert_eq!(kept, expected);
        prop_assert_eq!(has_outdated_key(&keyring, &listed), has_unproven_key);
    }
}
