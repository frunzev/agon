use std::collections::BTreeMap;

use agon_modules::workspaces::{
    DeviceProblem, UnreadableSealedText, WorkspaceKeyring, list_current_keys,
};
use agon_shared::encryption::{
    SEALED_TEXT_PREFIX, WorkspaceKey, WorkspaceKeyChain, seal_address,
    seal_name, seal_text,
};
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};

use crate::made_up_device::{
    chain_at, fail, hand_chain, new_identity, workspace_number,
};

const MOST_KEYS: usize = 4;
const MOST_CHANGES: usize = 5;
const LONGEST_TEXT: usize = 200;
const HEX_BASE: u32 = 16;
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
    let any_letters =
        vec(any::<char>(), 0..LONGEST_TEXT).prop_map(String::from_iter);
    prop_oneof![
        Just(String::new()),
        "[ \t\n\"\\\\]{0,4}sealed-v1:[0-9a-f]{0,12}\"?",
        "[\u{202E}\u{200B}\u{FEFF}é漢😀\r\u{7F}a-z ]{0,12}",
        any_letters,
    ]
}

fn change_digit(sealed: &str, place: Index, shift: u32) -> Option<String> {
    let start = SEALED_TEXT_PREFIX.len();
    let position = start + place.index(sealed.len() - start);
    let mut letters = Vec::from_iter(sealed.chars());
    let digit = letters[position].to_digit(HEX_BASE)?;
    letters[position] =
        char::from_digit((digit + shift) % HEX_BASE, HEX_BASE)?;
    Some(String::from_iter(letters))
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
        unknown in MOST_KEYS..usize::MAX,
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let keyring = hold(&keys, &held)?;

        for position in (0..MOST_KEYS).chain([unknown]) {
            let workspace_id = workspace_number(position);
            match keyring.key_for(workspace_id) {
                Ok(found) => {
                    prop_assert!(held.contains(&position));
                    prop_assert_eq!(
                        found.to_bytes(), keys[position].to_bytes()
                    );
                }
                Err(problem) => {
                    prop_assert!(!held.contains(&position));
                    prop_assert_eq!(problem.to_string(), format!(
                        "this device holds no key for workspace {}",
                        workspace_id.0,
                    ));
                    prop_assert!(matches!(
                        problem,
                        DeviceProblem::MissingWorkspaceKey(missing)
                            if missing == workspace_id
                    ));
                }
            }
        }
    }

    #[test]
    fn test_narrowed_to_property_keeps_only_the_named_workspace(
        held in some_positions(),
        named in 0..MOST_KEYS,
        text in any_text(),
    ) {
        let keys = generate_keys(MOST_KEYS)?;
        let keyring = hold(&keys, &held)?;
        let named_id = workspace_number(named);

        let narrowed = keyring.narrowed_to(named_id);

        prop_assert_eq!(narrowed.is_ok(), held.contains(&named));
        if let Ok(narrowed) = narrowed {
            let kept: Vec<_> = narrowed.workspace_ids().collect();
            prop_assert_eq!(kept, vec![named_id]);
            for (position, key) in keys.iter().enumerate() {
                let sealed = seal_text(key, &text).map_err(fail)?;
                let opened = narrowed.open_text(&sealed);
                prop_assert_eq!(opened.is_ok(), position == named);
            }
        }
    }

    #[test]
    fn test_narrowed_to_property_opens_what_older_keys_sealed(
        generation in 0..=MOST_CHANGES,
        text in any_text(),
    ) {
        let owner = new_identity()?;
        let chain = chain_at(generation)?;
        let sealed = seal_text(chain.first(), &text).map_err(fail)?;
        let named_id = workspace_number(0);
        let handed = hand_chain(&owner, &owner, named_id, &chain)?;
        let keyring = WorkspaceKeyring::open_sealed_keys(&owner, &[handed])
            .map_err(fail)?;

        let narrowed = keyring.narrowed_to(named_id).map_err(fail)?;

        prop_assert_eq!(narrowed.open_text(&sealed), Ok(text));
    }

    #[test]
    fn test_keyring_property_a_changed_text_is_unreadable(
        text in any_text(),
        position in any::<Index>(),
        shift in 1..HEX_BASE,
        made_up in any::<String>(),
    ) {
        let keys = generate_keys(1)?;
        let keyring = hold(&keys, &[0])?;
        let sealed = seal_text(&keys[0], &text).map_err(fail)?;
        let cut = &sealed[..position.index(sealed.len())];

        let changed = change_digit(&sealed, position, shift)
            .ok_or_else(|| fail("the sealed text has no digit there"))?;

        prop_assert_ne!(&changed, &sealed);
        for broken in [cut, &format!("{sealed}00"), &made_up, &changed] {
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
        generations in vec(0..=MOST_CHANGES, 0..4),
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
