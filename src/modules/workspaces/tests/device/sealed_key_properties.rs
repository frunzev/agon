use std::slice::from_ref;

use agon_modules::workspaces::{
    DeviceProblem, SealedWorkspaceKey, WorkspaceKeyring,
};
use agon_shared::encryption::{
    SecurityError, open_sealed, seal_for, seal_text,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::made_up_device::{
    chain_at, change_key_often, fail, hand_chain, new_identity,
    workspace_number,
};

const MOST_KEYS: usize = 4;
const MOST_CHANGES: usize = 5;
const KEY_LENGTH: usize = 32;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn test_open_sealed_keys_property_every_handed_key_is_held(
        generations in vec(0..=MOST_CHANGES, 1..MOST_KEYS),
        text in any::<String>(),
    ) {
        let (own, sender) = (new_identity()?, new_identity()?);
        let mut chains = Vec::new();
        let mut handed = Vec::new();
        for (number, generation) in generations.into_iter().enumerate() {
            let chain = chain_at(generation)?;
            let id = workspace_number(number);
            handed.push(hand_chain(&sender, &own, id, &chain)?);
            chains.push(chain);
        }

        let keyring =
            WorkspaceKeyring::open_sealed_keys(&own, &handed).map_err(fail)?;
        let foreign = WorkspaceKeyring::open_sealed_keys(&sender, &handed);

        prop_assert_eq!(keyring.workspace_ids().count(), chains.len());
        for (number, chain) in chains.iter().enumerate() {
            let held =
                keyring.chain_for(workspace_number(number)).map_err(fail)?;
            prop_assert_eq!(held.to_bytes(), chain.to_bytes());
            let sealed = seal_text(chain.current(), &text).map_err(fail)?;
            prop_assert_eq!(keyring.open_text(&sealed), Ok(text.clone()));
        }
        prop_assert!(matches!(foreign, Err(DeviceProblem::Security(_))));
    }

    #[test]
    fn test_open_sealed_keys_property_only_the_recipient_with_honest_words(
        generation in 0..=MOST_CHANGES,
        stated_generation in 0..=MOST_CHANGES as u64,
        position in any::<Index>(),
        flipped_bits in 1_u8..=u8::MAX,
    ) {
        let (own, stranger) = (new_identity()?, new_identity()?);
        let chains = change_key_often(generation)?;
        let workspace_id = workspace_number(0);
        let honest =
            hand_chain(&stranger, &own, workspace_id, &chains[generation])?;
        let restated = SealedWorkspaceKey {
            generation: stated_generation,
            ..honest.clone()
        };
        let mut changed = honest.clone();
        let place = position.index(changed.sealed_key.len());
        changed.sealed_key[place] ^= flipped_bits;
        let is_refused = |outcome: Result<_, DeviceProblem>| {
            matches!(outcome, Err(DeviceProblem::Security(_)))
        };

        let keyring =
            WorkspaceKeyring::open_sealed_keys(&own, from_ref(&honest))
                .map_err(fail)?;
        let chain = keyring.chain_for(workspace_id).map_err(fail)?;
        let first = keyring.first_key_for(workspace_id).map_err(fail)?;

        prop_assert_eq!(chain.to_bytes(), chains[generation].to_bytes());
        prop_assert_eq!(first.to_bytes(), chains[0].current().to_bytes());
        prop_assert_eq!(
            is_refused(WorkspaceKeyring::open_sealed_keys(&own, &[restated])),
            stated_generation != generation as u64
        );
        prop_assert!(is_refused(
            WorkspaceKeyring::open_sealed_keys(&stranger, &[honest])
        ));
        prop_assert!(is_refused(
            WorkspaceKeyring::open_sealed_keys(&own, &[changed])
        ));
    }

    #[test]
    fn test_open_sealed_keys_property_refuses_a_key_of_a_wrong_length(
        key_length in 0_usize..=100,
    ) {
        prop_assume!(key_length != KEY_LENGTH);
        let own = new_identity()?;
        let sealing_key = own.public_identity().sealing_public_key;
        let sealed_key =
            seal_for(&sealing_key, &vec![7; key_length]).map_err(fail)?;
        let mut handed =
            hand_chain(&own, &own, workspace_number(0), &chain_at(0)?)?;
        handed.sealed_key = sealed_key;

        let outcome = WorkspaceKeyring::open_sealed_keys(&own, &[handed]);

        prop_assert!(matches!(
            outcome,
            Err(DeviceProblem::Security(SecurityError::InvalidKey))
        ));
    }

    #[test]
    fn test_hand_over_key_property_never_shows_the_key(
        generation in 0..=MOST_CHANGES,
    ) {
        let (own, sender) = (new_identity()?, new_identity()?);
        let stranger = new_identity()?;
        let chain = chain_at(generation)?;
        let id = workspace_number(0);

        let sealed = hand_chain(&sender, &own, id, &chain)?.sealed_key;
        let again = hand_chain(&sender, &own, id, &chain)?.sealed_key;

        let plain = chain.to_bytes();
        let shows_a_key = plain.chunks(KEY_LENGTH).any(|key| {
            sealed.windows(KEY_LENGTH).any(|window| window == key)
        });
        let opened = open_sealed(&own, &sealed).map_err(fail)?;
        prop_assert!(!shows_a_key);
        prop_assert_eq!(opened.as_slice(), plain.as_slice());
        prop_assert!(open_sealed(&stranger, &sealed).is_err());
        prop_assert!(open_sealed(&sender, &sealed).is_err());
        prop_assert_ne!(sealed, again);
    }
}
