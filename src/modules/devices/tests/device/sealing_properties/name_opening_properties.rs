use agon_shared::encryption::{WorkspaceKey, seal_name, seal_text};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::entity_strategies::sample_keyring;
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::{
    SEALING_CASES, foreign_keyring, hostile_text_strategy, workspace_number,
};

const MOST_NAMES: usize = 4;
const UNREADABLE: &str = "(unreadable)";

fn words_after_a_name() -> impl Strategy<Value = String> {
    prop_oneof![
        "[ #:,!)][ -~]{0,20}",
        Just(".".to_owned()),
        Just(". ".to_owned())
    ]
}

fn write_sentence(
    start: &str,
    names: &[(String, String)],
    write_name: impl Fn(&str) -> Result<String, TestCaseError>,
) -> Result<String, TestCaseError> {
    let mut sentence = start.to_owned();
    for (name, words) in names {
        sentence.push_str(&write_name(name)?);
        sentence.push_str(words);
    }
    Ok(sentence)
}

fn write_sealed(
    key: &WorkspaceKey,
) -> impl Fn(&str) -> Result<String, TestCaseError> + '_ {
    |name| seal_name(&[key], name).map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_open_names_within_property_a_sentence_reads_as_written(
        start in "[ -~]{0,20}",
        names in vec(
            (hostile_text_strategy(), words_after_a_name()),
            0..MOST_NAMES,
        ),
    ) {
        let (key, keyring) =
            sample_keyring(workspace_number(3)).map_err(fail)?;
        let written =
            write_sentence(&start, &names, |name| Ok(name.to_owned()))?;
        let unreadable =
            write_sentence(&start, &names, |_| Ok(UNREADABLE.to_owned()))?;
        let stored = write_sentence(&start, &names, write_sealed(&key))?;

        prop_assert_eq!(keyring.open_names_within(&stored), written);
        let stranger = foreign_keyring().map_err(fail)?;
        prop_assert_eq!(stranger.open_names_within(&stored), unreadable);
    }

    #[test]
    fn test_open_name_property_only_own_or_plain_names_open(
        name in hostile_text_strategy(),
    ) {
        let (key, keyring) =
            sample_keyring(workspace_number(3)).map_err(fail)?;
        let sealed = seal_name(&[&key], &name).map_err(fail)?;

        prop_assert_eq!(keyring.open_name(&name).map_err(fail)?, &*name);
        prop_assert_eq!(keyring.open_name(&sealed).map_err(fail)?, name);
        let stranger = foreign_keyring().map_err(fail)?;
        prop_assert!(stranger.open_name(&sealed).is_err());
    }

    #[test]
    fn test_open_text_property_a_sealed_name_is_never_content(
        text in hostile_text_strategy(),
    ) {
        let (key, keyring) =
            sample_keyring(workspace_number(3)).map_err(fail)?;
        let name = seal_name(&[&key], &text).map_err(fail)?;
        let content = seal_text(&key, &text).map_err(fail)?;

        prop_assert!(keyring.open_text(&name).is_err());
        prop_assert!(keyring.open_name(&content).is_err());
    }
}
