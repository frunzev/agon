use agon_shared::encryption::SecurityError;
use agon_workspaces::{
    DeviceProblem, KeyHandover, KeyRecipient, WorkspaceKeyring, hand_over_key,
    hand_over_new_key, verify_key_handover, verify_membership,
};
use proptest::prelude::*;

use crate::samples::{
    chain_at, fail, hand_chain, new_identity, workspace_number,
};

const MOST_CHANGES: usize = 3;
const SEALING_KEY_LENGTH: usize = 32;

#[derive(Clone, Copy, Debug)]
enum Change {
    OtherWorkspace,
    OtherGeneration,
    OtherRecipient,
    OtherKey,
    OtherSender,
}

fn any_change() -> impl Strategy<Value = Change> {
    prop_oneof![
        Just(Change::OtherWorkspace),
        Just(Change::OtherGeneration),
        Just(Change::OtherRecipient),
        Just(Change::OtherKey),
        Just(Change::OtherSender),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn test_hand_over_key_property_the_signature_names_every_part(
        generation in 0..=MOST_CHANGES,
        change in any_change(),
    ) {
        let (sender, recipient) = (new_identity()?, new_identity()?);
        let workspace_id = workspace_number(1);
        let chain = chain_at(generation)?;
        let handed = hand_chain(&sender, &recipient, workspace_id, &chain)?;
        let other = hand_chain(&recipient, &sender, workspace_id, &chain)?;
        let own_key = recipient.public_identity().sealing_public_key;
        let other_key = sender.public_identity().sealing_public_key;
        let honest = KeyHandover {
            workspace_id,
            generation: handed.generation,
            recipient_sealing_key: &own_key,
            sealed_key: &handed.sealed_key,
        };
        let mut sender_key = &handed.sender_signing_public_key;
        let mut changed = honest;
        match change {
            Change::OtherWorkspace => {
                changed.workspace_id = workspace_number(2);
            }
            Change::OtherGeneration => changed.generation += 1,
            Change::OtherRecipient => {
                changed.recipient_sealing_key = &other_key;
            }
            Change::OtherKey => changed.sealed_key = &other.sealed_key,
            Change::OtherSender => {
                sender_key = &other.sender_signing_public_key;
            }
        }

        let signature = &handed.signature;
        let sender_public = sender.public_identity().signing_public_key;
        prop_assert_eq!(&handed.sender_signing_public_key, &sender_public);
        prop_assert!(
            verify_key_handover(&sender_public, &honest, signature).is_ok()
        );
        prop_assert!(
            verify_key_handover(sender_key, &changed, signature).is_err()
        );
    }

    #[test]
    fn test_hand_over_key_property_proves_only_the_recipient_a_member(
        generation in 0..=MOST_CHANGES,
    ) {
        let (sender, recipient) = (new_identity()?, new_identity()?);
        let workspace_id = workspace_number(1);
        let chain = chain_at(generation)?;
        let handed = hand_chain(&sender, &recipient, workspace_id, &chain)?;

        for (device, is_member) in [(&recipient, true), (&sender, false)] {
            let proven = verify_membership(
                chain.current(),
                workspace_id,
                &device.device_id(),
                &handed.membership_proof,
            );
            prop_assert_eq!(proven.is_ok(), is_member);
        }
    }

    #[test]
    fn test_hand_over_key_property_refuses_a_malformed_recipient(
        key_length in 0_usize..=64,
    ) {
        prop_assume!(key_length != SEALING_KEY_LENGTH);
        let sender = new_identity()?;
        let mut public = sender.public_identity();
        public.sealing_public_key = vec![9; key_length];
        let recipient = KeyRecipient::from(&public);

        let id = workspace_number(1);
        let outcome = hand_over_key(&sender, recipient, id, &chain_at(0)?);

        prop_assert!(matches!(
            outcome,
            Err(DeviceProblem::Security(SecurityError::InvalidKey))
        ));
    }

    #[test]
    fn test_hand_over_new_key_property_its_owner_begins_a_new_chain(
        number in any::<usize>(),
    ) {
        let owner = new_identity()?;
        let workspace_id = workspace_number(number);
        let mut keys = Vec::new();
        for _ in 0..2 {
            let handed =
                hand_over_new_key(&owner, workspace_id).map_err(fail)?;
            let keyring = WorkspaceKeyring::open_sealed_keys(&owner, &[handed])
                .map_err(fail)?;
            let chain = keyring.chain_for(workspace_id).map_err(fail)?;
            prop_assert_eq!(chain.generation(), 0);
            keys.push(chain.to_bytes());
        }
        prop_assert_ne!(&keys[0], &keys[1]);
    }
}
