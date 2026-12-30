use agon_modules::devices::FINGERPRINT_WORD_COUNT;
use proptest::prelude::*;
use serde_json::json;

use crate::pair_device::device::approver_pairing_properties::desk_cases::{
    check_changed_join_is_refused, check_joined_pairings,
};
use crate::support::approver_pairing_properties::approver_desk::{
    TRANSCRIPT_CHANGED, changing_rewrites, read_joiner_words, read_request,
};
use crate::support::approver_pairing_properties::meddling_server::JoiningRewrite;
use crate::support::pairing_steps::JOINING_NAME;
use crate::support::property_failure::fail;

const SCREEN_CASES: u32 = 2;
const MOST_READS: usize = 3;
const JOINING_ROLE: &str = "client";

#[test]
fn test_require_unchanged_join_property_a_changed_join_is_refused() {
    check_joined_pairings(
        SCREEN_CASES,
        &changing_rewrites(),
        |desk, joined, rewrite| {
            check_changed_join_is_refused(desk, joined, rewrite)
        },
    );
}

#[test]
fn test_require_unchanged_join_property_an_unchanged_join_reads_again() {
    check_joined_pairings(
        SCREEN_CASES,
        &(2..=MOST_READS),
        |desk, joined, read_count| {
            let mut screens = Vec::new();
            for _ in 0..read_count {
                screens.push(
                    read_request(&desk.approver, &joined.code)
                        .map_err(fail)?,
                );
            }
            for screen in &screens {
                prop_assert_eq!(&screen["joining"], &screens[0]["joining"]);
            }
            Ok(())
        },
    );
}

#[test]
fn test_require_unchanged_join_property_the_change_check_survives_a_reset() {
    check_joined_pairings(
        SCREEN_CASES,
        &changing_rewrites(),
        |desk, joined, rewrite| {
            let first =
                read_request(&desk.approver, &joined.code).map_err(fail)?;
            desk.server.rewrite_joining(Some(rewrite));
            read_request(&desk.approver, &joined.code).ok();
            desk.reset_meddling();
            let restored =
                read_request(&desk.approver, &joined.code).map_err(fail)?;
            let approved = desk.approve(&desk.approver, &joined.code);

            prop_assert_eq!(&restored["joining"], &first["joining"]);
            prop_assert!(approved.is_ok(), "{:?}", approved);
            Ok(())
        },
    );
}

#[test]
fn test_joiner_keys_of_property_the_shown_key_is_the_joiners_own() {
    check_joined_pairings(SCREEN_CASES, &Just(()), |desk, joined, ()| {
        let screen =
            read_request(&desk.approver, &joined.code).map_err(fail)?;
        let identity = joined.joiner.load_identity().map_err(fail)?;

        let own_key = identity.public_identity().sealing_public_key;
        prop_assert_eq!(
            &screen["joining"]["sealing_public_key"],
            &json!(own_key)
        );
        Ok(())
    });
}

#[test]
fn test_joiner_keys_of_property_each_key_alone_counts() {
    let key_rewrite = prop_oneof![
        Just(JoiningRewrite::SigningKey),
        Just(JoiningRewrite::SealingKey),
    ];

    check_joined_pairings(
        SCREEN_CASES,
        &key_rewrite,
        |desk, joined, rewrite| {
            read_request(&desk.approver, &joined.code).map_err(fail)?;
            desk.server.rewrite_joining(Some(rewrite));
            let changed = read_request(&desk.approver, &joined.code);
            desk.reset_meddling();

            prop_assert_eq!(changed, Err(TRANSCRIPT_CHANGED.to_owned()));
            Ok(())
        },
    );
}

#[test]
fn test_joiner_keys_of_property_a_key_swapped_before_the_words_is_shown() {
    check_joined_pairings(
        SCREEN_CASES,
        &Just(JoiningRewrite::SealingKey),
        |desk, joined, rewrite| {
            desk.server.rewrite_joining(Some(rewrite));
            let screen =
                read_request(&desk.approver, &joined.code).map_err(fail)?;
            desk.reset_meddling();
            let identity = joined.joiner.load_identity().map_err(fail)?;
            let approver_words =
                screen["joining"]["fingerprint_words"].clone();
            let joiner_words =
                read_joiner_words(&joined.joiner).map_err(fail)?;

            let own_key = json!(identity.public_identity().sealing_public_key);
            prop_assert_ne!(
                &screen["joining"]["sealing_public_key"],
                &own_key
            );
            prop_assert_ne!(approver_words, joiner_words);
            Ok(())
        },
    );
}

#[test]
fn test_describe_joining_property_names_the_joining_device() {
    check_joined_pairings(SCREEN_CASES, &Just(()), |desk, joined, ()| {
        let screen =
            read_request(&desk.approver, &joined.code).map_err(fail)?;

        let joining = &screen["joining"];
        prop_assert_eq!(&joining["name"], &json!(JOINING_NAME));
        prop_assert_eq!(&joining["role"], &json!(JOINING_ROLE));
        prop_assert!(joining["kind"].is_string(), "{}", joining);
        prop_assert!(joining["key_kind"].is_string(), "{}", joining);
        Ok(())
    });
}

#[test]
fn test_describe_joining_property_shows_a_fixed_number_of_words() {
    check_joined_pairings(SCREEN_CASES, &Just(()), |desk, joined, ()| {
        let screen =
            read_request(&desk.approver, &joined.code).map_err(fail)?;

        let words = screen["joining"]["fingerprint_words"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        prop_assert_eq!(words.len(), FINGERPRINT_WORD_COUNT, "{:?}", words);
        for word in &words {
            let text = word.as_str().unwrap_or_default();
            prop_assert!(!text.is_empty(), "{:?}", words);
            prop_assert!(text.chars().all(char::is_alphabetic), "{}", text);
        }
        Ok(())
    });
}

#[test]
fn test_describe_joining_property_the_screen_fields_are_complete() {
    check_joined_pairings(SCREEN_CASES, &Just(()), |desk, joined, ()| {
        let screen =
            read_request(&desk.approver, &joined.code).map_err(fail)?;

        let joining =
            screen["joining"].as_object().cloned().unwrap_or_default();
        let mut field_names: Vec<&str> =
            joining.keys().map(String::as_str).collect();
        field_names.sort_unstable();
        let expected = vec![
            "fingerprint_words",
            "key_kind",
            "kind",
            "name",
            "replaces",
            "role",
            "sealing_public_key",
        ];
        prop_assert_eq!(field_names, expected);
        Ok(())
    });
}
