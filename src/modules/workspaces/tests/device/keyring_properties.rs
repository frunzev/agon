use std::collections::BTreeMap;
use std::slice::from_ref;

use agon_modules::workspaces::{
    DeviceProblem, SealedWorkspaceKey, UnreadableSealedText, WorkspaceKeyring,
    list_current_keys,
};
use agon_shared::encryption::{
    WorkspaceKey, WorkspaceKeyChain, open_sealed, seal_address, seal_for,
    seal_name, seal_text,
};
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};

use crate::made_up_device::{
    chain_at, change_key_often, fail, hand_chain, new_identity,
    workspace_number,
};

const MOST_KEYS: usize = 4;
const MOST_CHANGES: usize = 5;
const KEY_LENGTH: usize = 32;
const SHOWN_BYTES: usize = 4;

fn generate_keys(count: usize) -> Result<Vec<WorkspaceKey>, TestCaseError> {
    let mut keys = Vec::new();
    for _ in 0..count {
        keys.push(WorkspaceKey::generate().map_err(fail)?);
    }
    Ok(keys)
}

fn hold(
    keys: &[WorkspaceKey],
    positions: &[usize],
) -> Result<WorkspaceKeyring, TestCaseError> {
    let mut held = BTreeMap::new();
    for position in positions {
        let key_bytes = keys[*position].to_bytes();
        let key = WorkspaceKey::from_bytes(key_bytes.as_ref());
        held.insert(workspace_number(*position), key.map_err(fail)?);
    }
    Ok(WorkspaceKeyring::from_keys(held))
}

fn any_text() -> impl Strategy<Value = String> {
    let any_letters = proptest::collection::vec(any::<char>(), 0..60)
        .prop_map(String::from_iter);
    prop_oneof![
        Just(String::new()),
        "[ \t\n\"]{0,4}sealed-v1:[0-9a-f]{0,12}\"?",
        any_letters,
    ]
}

fn some_positions() -> impl Strategy<Value = Vec<usize>> {
    subsequence(Vec::from_iter(0..MOST_KEYS), 0..=MOST_KEYS)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    #[test]
    fn test_keyring_property_opens_exactly_what_its_keys_sealed(
        held in some_positions(),
        text in any_text(),
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let keyring = hold(&keys, &held)?;

        prop_assert_eq!(keyring.list_keys().len(), held.len());
        for (position, key) in keys.iter().enumerate() {
            let is_held = held.contains(&position);
            let expected = |plain: String| {
                if is_held { Ok(plain) } else { Err(UnreadableSealedText) }
            };
            let sealed_text = seal_text(key, &text).map_err(fail)?;
            let sealed_name = seal_name(&[key], &text).map_err(fail)?;
            let sealed_address = seal_address(&[key], &text).map_err(fail)?;
            let within = format!("a {sealed_name} z");
            let shown = if is_held { text.as_str() } else { "(unreadable)" };

            prop_assert_eq!(
                keyring.open_text(&sealed_text), expected(text.clone())
            );
            prop_assert_eq!(
                keyring.open_name(&sealed_name), expected(text.clone())
            );
            prop_assert_eq!(
                keyring.open_address(&sealed_address), expected(text.clone())
            );
            prop_assert_eq!(
                keyring.open_names_within(&within), format!("a {shown} z")
            );
        }
    }

    #[test]
    fn test_keyring_property_a_missing_key_names_its_workspace(
        held in some_positions(),
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let keyring = hold(&keys, &held)?;

        for (position, key) in keys.iter().enumerate() {
            let workspace_id = workspace_number(position);
            match keyring.key_for(workspace_id) {
                Ok(found) => {
                    prop_assert!(held.contains(&position));
                    prop_assert_eq!(found.to_bytes(), key.to_bytes());
                }
                Err(problem) => {
                    prop_assert!(!held.contains(&position));
                    prop_assert_eq!(problem.to_string(), format!(
                        "this device holds no key for workspace {}",
                        workspace_id.0,
                    ));
                }
            }
        }
    }

    #[test]
    fn test_keyring_property_a_changed_text_is_unreadable(
        text in any_text(),
        position in any::<Index>(),
        made_up in any::<String>(),
    ) {
        let keys = generate_keys(1)?;
        let keyring = hold(&keys, &[0])?;
        let sealed = seal_text(&keys[0], &text).map_err(fail)?;
        let cut = &sealed[..position.index(sealed.len())];

        for broken in [cut, &format!("{sealed}00"), &made_up] {
            prop_assert_eq!(
                keyring.open_text(broken), Err(UnreadableSealedText)
            );
        }
    }

    #[test]
    fn test_keys_for_scope_property_covers_the_scope_and_the_named_one(
        held in some_positions(),
        covered in some_positions(),
        is_everywhere in any::<bool>(),
        named in 0..MOST_KEYS,
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let keyring = hold(&keys, &held)?;
        let named_id = workspace_number(named);
        let scope = if is_everywhere {
            WorkspaceScope::AllWorkspaces
        } else {
            let workspaces =
                covered.into_iter().map(workspace_number).collect();
            WorkspaceScope::OnlyWorkspaces { workspaces }
        };

        let found = keyring.keys_for_scope(named_id, &scope);

        prop_assert_eq!(found.is_ok(), held.contains(&named));
        if let Ok(found) = found {
            let found: Vec<_> =
                found.into_iter().map(WorkspaceKey::to_bytes).collect();
            let expected: Vec<_> = held
                .iter()
                .filter(|position| {
                    let id = workspace_number(**position);
                    id == named_id || workspace_scope_includes(&scope, id)
                })
                .map(|position| keys[*position].to_bytes())
                .collect();
            prop_assert_eq!(found, expected);
        }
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
        prop_assume!(
            key_length == 0 || !key_length.is_multiple_of(KEY_LENGTH)
        );
        let own = new_identity()?;
        let sealing_key = own.public_identity().sealing_public_key;
        let sealed_key =
            seal_for(&sealing_key, &vec![7; key_length]).map_err(fail)?;
        let mut handed =
            hand_chain(&own, &own, workspace_number(0), &chain_at(0)?)?;
        handed.sealed_key = sealed_key;

        let outcome = WorkspaceKeyring::open_sealed_keys(&own, &[handed]);

        prop_assert!(matches!(outcome, Err(DeviceProblem::Security(_))));
    }

    #[test]
    fn test_hand_over_key_property_never_shows_the_key(
        generation in 0..=MOST_CHANGES,
    ) {
        let (own, stranger) = (new_identity()?, new_identity()?);
        let chain = chain_at(generation)?;
        let id = workspace_number(0);

        let sealed = hand_chain(&stranger, &own, id, &chain)?.sealed_key;
        let again = hand_chain(&stranger, &own, id, &chain)?.sealed_key;

        let plain = chain.to_bytes();
        let shows_a_key = plain.chunks(KEY_LENGTH).any(|key| {
            sealed.windows(KEY_LENGTH).any(|window| window == key)
        });
        let opened = open_sealed(&own, &sealed).map_err(fail)?;
        prop_assert!(!shows_a_key);
        prop_assert_eq!(opened.as_slice(), plain.as_slice());
        prop_assert!(open_sealed(&stranger, &sealed).is_err());
        prop_assert_ne!(sealed, again);
    }

    #[test]
    fn test_keyring_property_its_debug_text_shows_no_key(
        held in some_positions(),
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let shown = format!("{:?}", hold(&keys, &held)?);

        for key in &keys {
            let bytes = key.to_bytes();
            let first_bytes = format!("{:?}", &bytes[..SHOWN_BYTES]);
            let is_shown = shown.contains(first_bytes.trim_end_matches(']'));
            prop_assert!(!is_shown);
        }
    }

    #[test]
    fn test_list_current_keys_property_gives_the_newest_of_each_chain(
        generations in proptest::collection::vec(0..=MOST_CHANGES, 0..4),
    ) {
        let mut chains = Vec::new();
        for generation in generations {
            chains.push(chain_at(generation)?);
        }
        let borrowed: Vec<&WorkspaceKeyChain> = chains.iter().collect();

        let current = list_current_keys(&borrowed);

        let mut expected = Vec::new();
        for chain in &chains {
            expected.push(chain.current().to_bytes());
        }
        let found: Vec<_> =
            current.into_iter().map(WorkspaceKey::to_bytes).collect();
        prop_assert_eq!(found, expected);
    }
}
