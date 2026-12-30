use std::slice;

use proptest::prelude::*;

use super::joined_device::{Flaw, Joined};
use crate::made_up_device::workspace_number;

const MOST_WORKSPACES: usize = 4;

fn any_flaw() -> impl Strategy<Value = Flaw> {
    prop_oneof![
        Just(Flaw::FromStranger),
        Just(Flaw::ForAnotherDevice),
        Just(Flaw::ForAnotherWorkspace),
        Just(Flaw::WithoutSignature),
        Just(Flaw::WithChangedKey),
        Just(Flaw::WithOtherGeneration),
        Just(Flaw::Unopenable),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn test_accept_workspaces_property_keys_of_trusted_clients_are_kept(
        workspace_count in 0..MOST_WORKSPACES,
    ) {
        let joined = Joined::join()?;
        let mut handed = Vec::new();
        for number in 0..workspace_count {
            let id = workspace_number(number);
            handed.push(joined.hand_from(&joined.founder, id)?);
        }

        let accepted = joined.accept(&[], &handed)?;

        prop_assert_eq!(accepted, joined.account_with(&handed));
    }

    #[test]
    fn test_accept_workspaces_property_a_flawed_key_opens_no_workspace(
        flaw in any_flaw(),
    ) {
        let joined = Joined::join()?;
        let honest = joined.hand_from(&joined.founder, workspace_number(0))?;
        let flawed = joined.hand_flawed(flaw, workspace_number(1))?;

        let accepted = joined.accept(&[], &[flawed, honest.clone()])?;

        prop_assert_eq!(accepted, joined.account_with(&[honest]));
    }

    #[test]
    fn test_accept_workspaces_property_no_other_first_key_replaces_a_known(
        flaw in proptest::option::of(any_flaw()),
    ) {
        let joined = Joined::join()?;
        let id = workspace_number(0);
        let known = joined.hand_from(&joined.founder, id)?;
        let offered = match flaw {
            Some(flaw) => joined.hand_flawed(flaw, id)?,
            None => joined.hand_from(&joined.founder, id)?,
        };

        let accepted = joined.accept(slice::from_ref(&known), &[offered])?;

        prop_assert_eq!(accepted.sealed_keys, vec![known]);
    }

    #[test]
    fn test_accept_workspaces_property_a_left_workspace_loses_its_key(
        known_count in 1..=MOST_WORKSPACES,
        kept_count in 0..=MOST_WORKSPACES,
    ) {
        let joined = Joined::join()?;
        let mut known = Vec::new();
        for number in 0..known_count {
            let id = workspace_number(number);
            known.push(joined.hand_from(&joined.founder, id)?);
        }
        let kept = &known[..kept_count.min(known_count)];

        let accepted = joined.accept(&known, kept)?;

        prop_assert_eq!(accepted, joined.account_with(kept));
    }
}
