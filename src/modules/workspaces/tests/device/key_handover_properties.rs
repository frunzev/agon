use agon_modules::workspaces::{
    DeviceProblem, KeyRecipient, WorkspaceKeyring, hand_over_key,
    hand_over_new_key,
};
use agon_shared::encryption::{
    SecurityError, encode_canonical_message, verify_signature,
};
use proptest::prelude::*;

use crate::made_up_device::{
    chain_at, fail, hand_chain, new_identity, workspace_number,
};

const MOST_CHANGES: usize = 3;
const SEALING_KEY_LENGTH: usize = 32;
const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";
const LATER_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/2";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn test_hand_over_key_property_signs_the_agreed_message(
        number in any::<usize>(),
        generation in 0..=MOST_CHANGES,
    ) {
        let (sender, recipient) = (new_identity()?, new_identity()?);
        let id = workspace_number(number);

        let chain = chain_at(generation)?;
        let handed = hand_chain(&sender, &recipient, id, &chain)?;

        let sender_key = sender.public_identity().signing_public_key;
        let recipient_key = recipient.public_identity().sealing_public_key;
        let stated_generation = (generation as u64).to_be_bytes();
        let workspace: &[u8] = id.0.as_bytes();
        let sealed_key = handed.sealed_key.as_slice();
        let message = if generation == 0 {
            encode_canonical_message(
                FIRST_KEY_DOMAIN,
                &[workspace, &recipient_key, sealed_key],
            )
        } else {
            encode_canonical_message(
                LATER_KEY_DOMAIN,
                &[workspace, &stated_generation, &recipient_key, sealed_key],
            )
        };
        prop_assert_eq!(handed.workspace_id, id);
        prop_assert_eq!(handed.generation, generation as u64);
        prop_assert_eq!(&handed.sender_signing_public_key, &sender_key);
        prop_assert_eq!(
            verify_signature(&sender_key, &message, &handed.signature), Ok(())
        );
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
