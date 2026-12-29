use std::slice::from_ref;

use agon_shared::encryption::{DeviceIdentity, WorkspaceKeyChain};
use agon_workspaces::SealedWorkspaceKey;
use proptest::prelude::*;

use crate::joined_device::Joined;
use crate::key_history::change_key_often;
use crate::made_up_device::{
    chain_at, hand_chain, new_identity, workspace_number,
};

const MOST_CHANGES: usize = 6;

fn hand_from(
    joined: &Joined,
    sender: &DeviceIdentity,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    hand_chain(sender, &joined.desk.identity, workspace_number(0), chain)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn test_accept_workspaces_property_only_a_newer_key_replaces_the_known(
        known_generation in 0..=MOST_CHANGES,
        offered_generation in 0..=MOST_CHANGES,
        is_continued in any::<bool>(),
        is_from_founder in any::<bool>(),
    ) {
        let joined = Joined::join()?;
        let stranger = new_identity()?;
        let chains = change_key_often(MOST_CHANGES)?;
        let made_up = chain_at(offered_generation)?;
        let offered_chain = if is_continued {
            &chains[offered_generation]
        } else {
            &made_up
        };
        let sender =
            if is_from_founder { &joined.founder } else { &stranger };
        let known =
            hand_from(&joined, &joined.founder, &chains[known_generation])?;
        let offered = hand_from(&joined, sender, offered_chain)?;

        let accepted = joined.accept(from_ref(&known), from_ref(&offered))?;

        let is_newer = offered_generation > known_generation;
        let is_replaced = is_newer && is_continued && is_from_founder;
        let expected = if is_replaced { offered } else { known };
        prop_assert_eq!(accepted.sealed_keys, vec![expected]);
    }

    #[test]
    fn test_accept_workspaces_property_hiding_brings_no_old_key_back(
        known_generation in 0..=MOST_CHANGES,
        offered_generation in 0..=MOST_CHANGES,
    ) {
        let joined = Joined::join()?;
        let chains = change_key_often(MOST_CHANGES)?;
        let founder = &joined.founder;
        let known = hand_from(&joined, founder, &chains[known_generation])?;
        let offered =
            hand_from(&joined, founder, &chains[offered_generation])?;

        let first = joined.accept(&[], from_ref(&known))?.sealed_keys;
        let while_hidden = joined.accept(&first, &[])?.sealed_keys;
        let shown_again =
            joined.accept(&while_hidden, from_ref(&offered))?.sealed_keys;

        prop_assert_eq!(first, vec![known]);
        prop_assert!(while_hidden.is_empty());
        let is_old = offered_generation < known_generation;
        let expected = if is_old { vec![] } else { vec![offered] };
        prop_assert_eq!(shown_again, expected);
    }
}
