use std::time::Duration;

use proptest::prelude::*;
use serde_json::json;

use crate::support::hidden_names::{
    hidden_names_strategy, list_known_texts, list_words, list_words_in,
    read_everything, use_every_name,
};
use crate::support::kept_keys::copy_kept_keys;
use crate::support::plain_names::make_names_plain;
use crate::support::property_failure::fail;
use crate::support::waiting::wait_for;

const HIDDEN_NAME_CASES: u32 = 2;
const SEALED_PREFIX: &str = "sealed-v1:";
const SEALING_LIMIT: Duration = Duration::from_secs(20);
const SEALED_LOG: &str = "Encrypted the names in the earlier log";
const NO_WORDS: Vec<String> = Vec::new();

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HIDDEN_NAME_CASES))]

    #[test]
    fn test_seal_name_property_the_server_never_learns_a_name(
        names in hidden_names_strategy(),
    ) {
        let work = use_every_name(&names).map_err(fail)?;
        let claimed = &work.claimed;

        let claimed_title = &claimed.assignment.task.title;
        prop_assert_eq!(claimed_title, &names.started_title);
        let server = &claimed.prepared.server;
        for known_text in list_known_texts(server).map_err(fail)? {
            let known_words = list_words_in(&known_text, &names);
            prop_assert_eq!(known_words, NO_WORDS, "{}", known_text);
        }
        let shown = read_everything(claimed).map_err(fail)?;
        let shown_words = list_words_in(&shown, &names);
        prop_assert_eq!(shown_words, list_words(&names), "{}", &shown);
        prop_assert!(!shown.contains(SEALED_PREFIX), "{}", shown);
    }

    #[test]
    fn test_seal_name_property_names_from_before_are_hidden_at_the_start(
        names in hidden_names_strategy(),
    ) {
        let mut work = use_every_name(&names).map_err(fail)?;
        let prepared = &mut work.claimed.prepared;
        let data_folder = prepared.device.data_directory.path();
        let keyring = copy_kept_keys(data_folder).map_err(fail)?;
        prepared
            .server
            .rewrite_stored_state(|state| make_names_plain(state, &keyring))
            .map_err(fail)?;
        let stored = prepared.server.read_stored_state().map_err(fail)?;
        let stored_words = list_words_in(&stored, &names);
        prop_assert_eq!(stored_words, list_words(&names), "{}", stored);

        prepared.device.restart().map_err(fail)?;

        wait_for(SEALING_LIMIT, "every name to be encrypted", || {
            let stored = prepared.server.read_stored_state()?;
            Ok(list_words_in(&stored, &names).is_empty().then_some(()))
        })
        .map_err(fail)?;
        let shown = read_everything(&work.claimed).map_err(fail)?;
        let shown_words = list_words_in(&shown, &names);
        prop_assert_eq!(shown_words, list_words(&names), "{}", &shown);
        prop_assert!(!shown.contains(SEALED_PREFIX), "{}", &shown);
        let device = &work.claimed.prepared.device;
        let log = device.run(&json!({ "command": "list_audit" }));
        let log = log.map_err(fail)?;
        prop_assert_eq!(&log["intact"], &json!(true));
        prop_assert!(log.to_string().contains(SEALED_LOG), "{}", log);
    }
}
