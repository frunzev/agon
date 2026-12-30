use std::collections::BTreeSet;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::pair_device::device::approver_pairing_properties::desk_cases::{
    check_joined_pairings, check_on_desk,
};
use crate::support::approver_pairing_properties::approver_desk::{
    APPROVED_STATE, ApproverDesk, JoinedPairing, WAITING_STATE,
    WORDS_NOT_READY, read_approver_words, read_join_state, read_request,
    refusing_endings, start_pairing,
};
use crate::support::approver_pairing_properties::meddling_server::JoiningRewrite;
use crate::support::property_failure::fail;

const PAIRING_CASES: u32 = 2;
const MOST_READS: usize = 3;
const PAIRING_SCREEN_FIELDS: [&str; 6] = [
    "code",
    "display_code",
    "server_address",
    "started_at",
    "expires_at",
    "joining",
];
const NOBODY_JOINED: &str = "nobody has entered the pairing code yet";

fn join_after_counting_reveals(
    desk: &ApproverDesk,
) -> Result<(JoinedPairing, usize), TestCaseError> {
    let reveals_before = desk.server.list_revealed_nonces().len();
    let joined = desk.start_and_join().map_err(fail)?;
    Ok((joined, reveals_before))
}

#[test]
fn test_read_pairing_request_property_shows_the_session_before_a_join() {
    check_on_desk(PAIRING_CASES, &any::<bool>(), |desk, uses_display_code| {
        let session = start_pairing(&desk.approver).map_err(fail)?;
        let asked_code = if uses_display_code {
            session["display_code"].clone()
        } else {
            session["code"].clone()
        };
        let request =
            read_request(&desk.approver, &asked_code).map_err(fail)?;

        let fields = session.as_object().cloned().unwrap_or_default();
        let field_names: BTreeSet<&str> =
            fields.keys().map(String::as_str).collect();
        prop_assert_eq!(field_names, BTreeSet::from(PAIRING_SCREEN_FIELDS));
        prop_assert_eq!(&session["joining"], &Value::Null);
        prop_assert_eq!(
            &session["server_address"],
            &json!(desk.server.address)
        );
        prop_assert_eq!(request, session);
        Ok(())
    });
}

#[test]
fn test_read_pairing_request_property_repeated_reads_show_one_screen() {
    check_joined_pairings(
        PAIRING_CASES,
        &(2..=MOST_READS),
        |desk, joined, read_count| {
            let first =
                read_request(&desk.approver, &joined.code).map_err(fail)?;

            for _ in 1..read_count {
                let again = read_request(&desk.approver, &joined.code)
                    .map_err(fail)?;
                prop_assert_eq!(&again, &first);
            }
            prop_assert!(first["joining"].is_object(), "{}", first);
            Ok(())
        },
    );
}

#[test]
fn test_approve_pairing_property_the_joiner_ends_approved() {
    check_joined_pairings(
        PAIRING_CASES,
        &(1..=MOST_READS),
        |desk, joined, read_count| {
            for _ in 0..read_count {
                read_request(&desk.approver, &joined.code).map_err(fail)?;
            }
            let approved = desk.approve(&desk.approver, &joined.code);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;
            let again = desk.approve(&desk.approver, &joined.code);

            prop_assert_eq!(approved, Ok(Value::Null));
            prop_assert_eq!(join_state, json!(APPROVED_STATE));
            prop_assert!(again.is_err(), "{:?}", again);
            Ok(())
        },
    );
}

#[test]
fn test_approve_pairing_property_nobody_joined_nothing_to_approve() {
    check_on_desk(PAIRING_CASES, &(1..=MOST_READS), |desk, attempt_count| {
        let session = start_pairing(&desk.approver).map_err(fail)?;
        for _ in 0..attempt_count {
            let refused = desk.approve(&desk.approver, &session["code"]);
            prop_assert_eq!(refused, Err(NOBODY_JOINED.to_owned()));
        }
        Ok(())
    });
}

#[test]
fn test_approve_pairing_property_waits_for_the_joiner_nonce() {
    check_joined_pairings(
        PAIRING_CASES,
        &(1..=MOST_READS),
        |desk, joined, attempt_count| {
            desk.server
                .rewrite_joining(Some(JoiningRewrite::HiddenJoinerNonce));
            let mut refusals = Vec::new();
            for _ in 0..attempt_count {
                refusals.push(desk.approve(&desk.approver, &joined.code));
            }
            let hidden_request = read_request(&desk.approver, &joined.code);
            desk.reset_meddling();
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            for refusal in refusals {
                prop_assert_eq!(refusal, Err(WORDS_NOT_READY.to_owned()));
            }
            let hidden_request = hidden_request.map_err(fail)?;
            prop_assert_eq!(&hidden_request["joining"], &Value::Null);
            prop_assert_eq!(join_state, json!(WAITING_STATE));
            Ok(())
        },
    );
}

#[test]
fn test_agree_on_transcript_property_the_nonce_is_revealed_once() {
    check_on_desk(PAIRING_CASES, &(1..=MOST_READS), |desk, read_count| {
        let (joined, reveals_before) = join_after_counting_reveals(desk)?;
        let code = &joined.code;
        for _ in 0..read_count {
            read_request(&desk.approver, code).map_err(fail)?;
        }
        desk.approve(&desk.approver, code).map_err(fail)?;

        let reveals_after = desk.server.list_revealed_nonces().len();
        prop_assert_eq!(reveals_after - reveals_before, 1);
        Ok(())
    });
}

#[test]
fn test_agree_on_transcript_property_no_reveal_without_the_joiner_nonce() {
    check_on_desk(PAIRING_CASES, &(1..=MOST_READS), |desk, read_count| {
        let (joined, reveals_before) = join_after_counting_reveals(desk)?;
        let code = &joined.code;
        desk.server
            .rewrite_joining(Some(JoiningRewrite::HiddenJoinerNonce));
        let mut screens = Vec::new();
        for _ in 0..read_count {
            screens.push(read_request(&desk.approver, code));
        }
        let reveals_after = desk.server.list_revealed_nonces().len();
        desk.reset_meddling();

        for screen in screens {
            let screen = screen.map_err(fail)?;
            prop_assert_eq!(&screen["joining"], &Value::Null);
        }
        prop_assert_eq!(reveals_after, reveals_before);
        Ok(())
    });
}

#[test]
fn test_end_pairing_here_property_an_ended_code_cannot_be_approved() {
    check_joined_pairings(
        PAIRING_CASES,
        &refusing_endings(),
        |desk, joined, ending| {
            read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
            desk.end(&desk.approver, ending, &joined.code)
                .map_err(fail)?;
            let approved = desk.approve(&desk.approver, &joined.code);
            let join_state = read_join_state(&joined.joiner).map_err(fail)?;

            prop_assert!(approved.is_err(), "{:?}", approved);
            prop_assert_eq!(join_state, ending.expected_join_state());
            Ok(())
        },
    );
}
