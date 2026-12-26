use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::answer_changing_server::ChangedRoute;
use crate::support::test_device::fail;
use crate::tampered_answer_properties::tampered_desk::open_tampered_desk_or_panic;

const WORKSPACE_CASES: u32 = 2;
const WORKSPACE_NAME_PATTERN: &str = "[a-z]{3,10}";
const DEVICES_ROUTE: &str = "/devices";
const ACCOUNTS_ROUTE: &str = "/accounts";

fn shorten_sealing_keys(devices: &mut Value) {
    for device in devices.as_array_mut().into_iter().flatten() {
        device["sealing_public_key"] = json!([7]);
    }
}

fn hide_workspaces(account: &mut Value) {
    account["workspaces"] = json!([]);
}

#[test]
fn test_create_workspace_property_a_hidden_workspace_is_not_claimed() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(WORKSPACE_CASES));

    let outcome = runner.run(&WORKSPACE_NAME_PATTERN, |name| {
        desk.server.change_answers(ChangedRoute {
            route_start: ACCOUNTS_ROUTE,
            change: hide_workspaces,
        });
        let created = desk
            .approver
            .run(&json!({ "command": "create_workspace", "name": name }));
        desk.server.answer_honestly();

        let problem = created.err().unwrap_or_default();
        prop_assert!(problem.starts_with("workspace "), "{}", problem);
        prop_assert!(problem.ends_with(" was not found"), "{}", problem);
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_add_device_to_workspace_property_a_malformed_key_adds_nobody() {
    let desk = open_tampered_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(WORKSPACE_CASES));

    let outcome = runner.run(&WORKSPACE_NAME_PATTERN, |name| {
        let waiting = desk.start_join().map_err(fail)?;
        desk.approve(&waiting).map_err(fail)?;
        let joined = waiting
            .joiner
            .run(&json!({ "command": "join_status" }))
            .map_err(fail)?;
        let workspace = desk
            .approver
            .run(&json!({ "command": "create_workspace", "name": name }))
            .map_err(fail)?;
        let add_device = json!({
            "command": "add_device_to_workspace",
            "workspace_id": workspace["id"],
            "device_id": joined["device"]["id"],
        });
        desk.server.change_answers(ChangedRoute {
            route_start: DEVICES_ROUTE,
            change: shorten_sealing_keys,
        });
        let refused = desk.approver.run(&add_device);
        desk.server.answer_honestly();
        let added = desk.approver.run(&add_device);

        prop_assert!(refused.is_err(), "{:?}", refused);
        prop_assert_eq!(added, Ok(Value::Null));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
