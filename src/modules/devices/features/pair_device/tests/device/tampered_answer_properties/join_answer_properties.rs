use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::answer_changing_server::{AnswerChange, ChangedRoute};
use crate::support::join_finishing::confirm_shown_words;
use crate::support::property_failure::fail;
use crate::support::response_rewriting::shift_first_byte;
use crate::support::tampered_answer_properties::tampered_desk::open_tampered_desk_or_panic;
use crate::support::test_device::TestDevice;

const JOIN_CASES: u32 = 2;
const MOST_READS: usize = 3;
const JOIN_STATUS_START: &str = "/pairing/join/";
const PAIRING_SESSION_START: &str = "/pairing/sessions/";
const FORGED_APPROVALS: [AnswerChange; 9] = [
    forge_approver_nonce,
    damage_workspace_keys,
    forge_account_device,
    forge_introduction,
    forge_approval_signature,
    forge_key_signature,
    forge_granted_role,
    forge_granted_name,
    drop_grant,
];

fn forge_approver_nonce(status: &mut Value) {
    shift_first_byte(&mut status["approver_nonce"]);
}

fn damage_workspace_keys(status: &mut Value) {
    status["account"]["sealed_workspace_keys"][0]["sealed_key"] =
        json!([1, 2, 3]);
}

fn forge_account_device(status: &mut Value) {
    shift_first_byte(&mut status["account"]["device"]["signing_public_key"]);
}

fn forge_introduction(status: &mut Value) {
    shift_first_byte(&mut status["introduction"]);
}

fn forge_approval_signature(status: &mut Value) {
    shift_first_byte(&mut status["approval_signature"]);
}

fn forge_key_signature(status: &mut Value) {
    let sealed_key = &mut status["account"]["sealed_workspace_keys"][0];
    shift_first_byte(&mut sealed_key["signature"]);
}

fn forge_granted_role(status: &mut Value) {
    status["account"]["device"]["role"] = json!("runner");
}

fn forge_granted_name(status: &mut Value) {
    status["account"]["device"]["name"] = json!("another-laptop");
}

fn drop_grant(status: &mut Value) {
    status["account"]["device"]["grant"] = Value::Null;
}

fn expire_join(status: &mut Value) {
    *status = json!({ "state": "expired" });
}

fn shorten_joiner_sealing_key(request: &mut Value) {
    request["joining"]["sealing_public_key"] = json!([7]);
}

fn read_join_status(joiner: &TestDevice) -> Result<Value, String> {
    joiner.run(&json!({ "command": "join_status" }))
}

fn read_status(joiner: &TestDevice) -> Result<Value, String> {
    joiner.run(&json!({ "command": "status" }))
}

#[test]
fn test_read_join_status_property_a_forged_approval_is_never_accepted() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(JOIN_CASES));

    let outcome = runner.run(&(1..=MOST_READS), |read_count| {
        for change in FORGED_APPROVALS {
            let waiting = desk.start_join().map_err(fail)?;
            desk.approve(&waiting).map_err(fail)?;
            confirm_shown_words(&|command| waiting.joiner.run(command))
                .map_err(fail)?;
            desk.server.change_answers(ChangedRoute {
                route_start: JOIN_STATUS_START,
                change,
            });
            let mut forged_reads = Vec::new();
            for _ in 0..read_count {
                forged_reads.push(read_join_status(&waiting.joiner));
            }
            let forged_status = read_status(&waiting.joiner).map_err(fail)?;
            desk.server.answer_honestly();
            let honest = read_join_status(&waiting.joiner).map_err(fail)?;

            for forged_read in forged_reads {
                prop_assert!(forged_read.is_err(), "{:?}", forged_read);
            }
            prop_assert_eq!(&forged_status["account"], &Value::Null);
            prop_assert_eq!(&honest["state"], &json!("approved"));
        }
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_read_join_status_property_an_expired_join_is_forgotten() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(JOIN_CASES));

    let outcome = runner.run(&(1..=MOST_READS), |read_count| {
        let waiting = desk.start_join().map_err(fail)?;
        for _ in 0..read_count {
            let status = read_join_status(&waiting.joiner).map_err(fail)?;
            prop_assert_eq!(&status["state"], &json!("waiting"));
        }
        desk.server.change_answers(ChangedRoute {
            route_start: JOIN_STATUS_START,
            change: expire_join,
        });
        let expired = read_join_status(&waiting.joiner);
        desk.server.answer_honestly();
        let status = read_status(&waiting.joiner).map_err(fail)?;

        let expected = json!({ "state": "expired", "fingerprint_words": [] });
        prop_assert_eq!(expired, Ok(expected));
        prop_assert_eq!(&status["pending_join"], &Value::Null);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_approve_pairing_property_a_malformed_joiner_key_gets_no_keys() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(JOIN_CASES));

    let outcome = runner.run(&(1..=MOST_READS), |attempt_count| {
        let waiting = desk.start_join().map_err(fail)?;
        desk.server.change_answers(ChangedRoute {
            route_start: PAIRING_SESSION_START,
            change: shorten_joiner_sealing_key,
        });
        let mut refusals = Vec::new();
        for _ in 0..attempt_count {
            refusals.push(desk.approve(&waiting));
        }
        desk.server.answer_honestly();
        let status = read_join_status(&waiting.joiner).map_err(fail)?;

        for refusal in refusals {
            prop_assert!(refusal.is_err(), "{:?}", refusal);
        }
        prop_assert_eq!(&status["state"], &json!("waiting"));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
