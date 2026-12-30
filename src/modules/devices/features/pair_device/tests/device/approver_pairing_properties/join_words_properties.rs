use proptest::prelude::*;
use serde_json::{Value, json};

use crate::pair_device::device::approver_pairing_properties::desk_cases::check_joined_pairings;
use crate::support::approver_pairing_properties::approver_desk::{
    APPROVED_STATE, ApproverDesk, JoinedPairing, WAITING_STATE,
    read_approver_words, read_joiner_status,
};
use crate::support::join_finishing::confirm_shown_words;
use crate::support::pairing_steps::{join_at_address, start_pairing_or_panic};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const WORDS_CASES: u32 = 2;
const MOST_READS: usize = 3;
const NO_PENDING_JOIN: &str = "no pairing request from this device is waiting";

#[derive(Clone, Copy, Debug)]
enum WordsAnswer {
    Yes,
    No,
}

#[derive(Clone, Copy, Debug)]
enum AnswerTime {
    BeforeTheApproval,
    AfterTheApproval,
}

fn answer_times() -> impl Strategy<Value = AnswerTime> {
    prop_oneof![
        Just(AnswerTime::BeforeTheApproval),
        Just(AnswerTime::AfterTheApproval),
    ]
}

fn answer_words(
    joiner: &TestDevice,
    answer: WordsAnswer,
) -> Result<(), TestCaseError> {
    match answer {
        WordsAnswer::Yes => {
            confirm_shown_words(&|command| joiner.run(command)).map_err(fail)
        }
        WordsAnswer::No => {
            let refused = refuse_words(joiner).map_err(fail)?;
            prop_assert_eq!(refused, Value::Null);
            Ok(())
        }
    }
}

fn refuse_words(joiner: &TestDevice) -> Result<Value, String> {
    joiner.run(&json!({ "command": "refuse_join_words" }))
}

fn approve_and_answer(
    desk: &ApproverDesk,
    joined: &JoinedPairing,
    answer: WordsAnswer,
    answer_time: AnswerTime,
) -> Result<Value, TestCaseError> {
    let words =
        read_approver_words(&desk.approver, &joined.code).map_err(fail)?;
    if matches!(answer_time, AnswerTime::BeforeTheApproval) {
        answer_words(&joined.joiner, answer)?;
    }
    let is_refused_before = matches!(
        (answer, answer_time),
        (WordsAnswer::No, AnswerTime::BeforeTheApproval)
    );
    let approved = desk.approve(&desk.approver, &joined.code);
    prop_assert_eq!(approved.is_err(), is_refused_before, "{:?}", approved);
    if matches!(answer_time, AnswerTime::AfterTheApproval) {
        answer_words(&joined.joiner, answer)?;
    }
    Ok(words)
}

fn read_node_status(device: &TestDevice) -> Result<Value, TestCaseError> {
    device.run(&json!({ "command": "status" })).map_err(fail)
}

#[test]
fn test_read_join_status_property_an_approval_alone_pairs_nobody() {
    check_joined_pairings(
        WORDS_CASES,
        &(1..=MOST_READS),
        |desk, joined, read_count| {
            let words = read_approver_words(&desk.approver, &joined.code)
                .map_err(fail)?;
            desk.approve(&desk.approver, &joined.code).map_err(fail)?;

            for _ in 0..read_count {
                let status =
                    read_joiner_status(&joined.joiner).map_err(fail)?;
                prop_assert_eq!(&status["state"], &json!(WAITING_STATE));
                prop_assert_eq!(&status["fingerprint_words"], &words);
                prop_assert_eq!(status.get("device"), None);
            }
            let status = read_node_status(&joined.joiner)?;
            prop_assert_eq!(&status["account"], &Value::Null);
            prop_assert!(status["pending_join"].is_object());
            Ok(())
        },
    );
}

#[test]
fn test_confirm_join_words_property_the_users_yes_lets_the_device_in() {
    check_joined_pairings(
        WORDS_CASES,
        &answer_times(),
        |desk, joined, answer_time| {
            let words = approve_and_answer(
                desk,
                joined,
                WordsAnswer::Yes,
                answer_time,
            )?;

            let status = read_joiner_status(&joined.joiner).map_err(fail)?;
            prop_assert_eq!(&status["state"], &json!(APPROVED_STATE));
            prop_assert_eq!(&status["fingerprint_words"], &words);
            let status = read_node_status(&joined.joiner)?;
            prop_assert!(status["account"].is_object());
            prop_assert_eq!(&status["pending_join"], &Value::Null);
            Ok(())
        },
    );
}

#[test]
fn test_confirm_join_words_property_other_words_let_nobody_in() {
    let drawn = (any::<prop::sample::Index>(), "[a-z]{1,12}");

    check_joined_pairings(
        WORDS_CASES,
        &drawn,
        |desk, joined, (position, other_word)| {
            let words = read_approver_words(&desk.approver, &joined.code)
                .map_err(fail)?;
            let mut other_words = words.clone();
            let word_count = words.as_array().map_or(0, Vec::len);
            let changed_position = position.index(word_count);
            prop_assume!(words[changed_position] != json!(other_word));
            other_words[changed_position] = json!(other_word);
            let confirmed = joined.joiner.run(&json!({
                "command": "confirm_join_words",
                "fingerprint_words": other_words,
            }));
            desk.approve(&desk.approver, &joined.code).map_err(fail)?;

            prop_assert_eq!(confirmed, Ok(Value::Null));
            let status = read_joiner_status(&joined.joiner).map_err(fail)?;
            prop_assert_eq!(&status["state"], &json!(WAITING_STATE));
            prop_assert_eq!(&status["fingerprint_words"], &words);
            Ok(())
        },
    );
}

#[test]
fn test_refuse_join_words_property_nothing_of_the_account_stays() {
    check_joined_pairings(
        WORDS_CASES,
        &answer_times(),
        |desk, joined, answer_time| {
            approve_and_answer(desk, joined, WordsAnswer::No, answer_time)?;

            let status = read_joiner_status(&joined.joiner);
            prop_assert_eq!(status, Err(NO_PENDING_JOIN.to_owned()));
            let status = read_node_status(&joined.joiner)?;
            prop_assert_eq!(&status["account"], &Value::Null);
            prop_assert_eq!(&status["pending_join"], &Value::Null);
            prop_assert_eq!(&status["server_address"], &Value::Null);
            Ok(())
        },
    );
}

#[test]
fn test_refuse_join_words_property_the_device_can_join_again() {
    check_joined_pairings(
        WORDS_CASES,
        &answer_times(),
        |desk, joined, answer_time| {
            approve_and_answer(desk, joined, WordsAnswer::No, answer_time)?;

            let (_, next_code) = start_pairing_or_panic(&desk.approver);
            let server_address = &desk.server.address;
            let rejoined =
                join_at_address(&joined.joiner, server_address, &next_code);

            prop_assert!(rejoined.is_ok(), "{:?}", rejoined);
            Ok(())
        },
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORDS_CASES))]

    #[test]
    fn test_confirm_join_words_property_without_a_join_nothing_is_kept(
        words in prop::collection::vec("[a-z]{1,12}", 0..8),
    ) {
        let device = TestDevice::start().map_err(fail)?;

        let confirmed = device.run(&json!({
            "command": "confirm_join_words",
            "fingerprint_words": words,
        }));
        let refused = refuse_words(&device);

        prop_assert_eq!(confirmed, Err(NO_PENDING_JOIN.to_owned()));
        prop_assert_eq!(refused, Err(NO_PENDING_JOIN.to_owned()));
        let status = read_node_status(&device)?;
        prop_assert_eq!(&status["pending_join"], &Value::Null);
    }
}
