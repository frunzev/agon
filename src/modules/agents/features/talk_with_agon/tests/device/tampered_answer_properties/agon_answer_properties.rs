use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::answer_changing_server::{AnswerChange, ChangedRoute};
use crate::support::property_failure::fail;
use crate::support::tampered_answer_properties::tampered_desk::{
    TamperedDesk, open_tampered_desk_or_panic,
};

const CHAT_CASES: u32 = 2;
const MESSAGES: &str = "[a-z]{3,20}";
const TASK_RUNS_START: &str = "/tasks/";
const TASKS_START: &str = "/tasks";
const DOER_FIELD: &str = "doer";
const WORKFLOW_ID: &str = "00000000-0000-0000-0000-000000000051";

fn hide_runs(runs: &mut Value) {
    *runs = json!([]);
}

fn hand_tasks_to_a_workflow(answer: &mut Value) {
    let Some(entries) = answer.as_array_mut() else {
        return;
    };
    for entry in entries {
        if let Some(doer) = entry.get_mut(DOER_FIELD) {
            *doer = json!({ "kind": "workflow", "workflow_id": WORKFLOW_ID });
        }
    }
}

fn lose_answer(answer: &mut Value) {
    *answer = Value::Null;
}

fn start_chat(desk: &TamperedDesk, message: &str) -> Result<Value, String> {
    desk.approver.run(&json!({
        "command": "start_agon_chat",
        "workspace_id": desk.account["workspaces"][0]["id"],
        "message": message,
    }))
}

fn find_chat(desk: &TamperedDesk) -> Result<Value, String> {
    desk.approver.run(&json!({ "command": "find_agon_chat" }))
}

fn check_chat_is_hidden_by(route_start: &'static str, change: AnswerChange) {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(CHAT_CASES));

    let outcome = runner.run(&MESSAGES, |message| {
        let started = start_chat(&desk, &message).map_err(fail)?;
        desk.server.change_answers(ChangedRoute {
            route_start,
            change,
        });
        let hidden = find_chat(&desk);
        desk.server.answer_honestly();
        let found = find_chat(&desk);

        prop_assert_eq!(hidden, Ok(Value::Null));
        prop_assert_eq!(found, Ok(started));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_start_chat_property_the_answer_to_the_save_is_enough() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(CHAT_CASES));

    let outcome = runner.run(&MESSAGES, |message| {
        desk.server.change_answers(ChangedRoute {
            route_start: TASKS_START,
            change: lose_answer,
        });
        let started = start_chat(&desk, &message);
        desk.server.answer_honestly();
        let found = find_chat(&desk).map_err(fail)?;

        prop_assert_eq!(&found["first_message"], &json!(message));
        prop_assert_eq!(started, Ok(found));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_find_latest_chat_property_a_chat_without_a_run_is_not_shown() {
    check_chat_is_hidden_by(TASK_RUNS_START, hide_runs);
}

#[test]
fn test_find_latest_chat_property_a_chat_of_a_workflow_is_not_shown() {
    check_chat_is_hidden_by(TASKS_START, hand_tasks_to_a_workflow);
}
