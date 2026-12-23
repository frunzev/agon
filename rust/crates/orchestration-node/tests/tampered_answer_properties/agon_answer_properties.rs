use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::answer_changing_server::ChangedRoute;
use crate::support::test_device::fail;
use crate::tampered_answer_properties::tampered_desk::open_tampered_desk_or_panic;

const CHAT_CASES: u32 = 3;
const TASK_RUNS_START: &str = "/tasks/";

fn hide_runs(runs: &mut Value) {
    *runs = json!([]);
}

#[test]
fn test_find_latest_chat_property_a_chat_without_a_run_is_not_shown() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(CHAT_CASES));
    let workspace_id = &desk.account["workspaces"][0]["id"];
    let find_chat = json!({
        "command": "find_agon_chat",
        "workspace_id": workspace_id,
    });

    let outcome = runner.run(&"[a-z]{3,20}", |message| {
        let started = desk
            .approver
            .run(&json!({
                "command": "start_agon_chat",
                "workspace_id": workspace_id,
                "message": message,
            }))
            .map_err(fail)?;
        desk.server.change_answers(ChangedRoute {
            route_start: TASK_RUNS_START,
            change: hide_runs,
        });
        let hidden = desk.approver.run(&find_chat);
        desk.server.answer_honestly();
        let found = desk.approver.run(&find_chat);

        prop_assert_eq!(hidden, Ok(Value::Null));
        prop_assert_eq!(found, Ok(started));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
