use std::collections::BTreeSet;

use agon_modules::tasks::{HeartbeatRequest, NodeRunnerServer, RunnerServer};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::support::command_builders::PreparedWorkspace;
use crate::support::command_handler_properties::handler_desk::{
    create_workspace, list_object_keys, read_own_device_id, read_problem,
    uuid_text_strategy,
};
use crate::support::error_description::describe;
use crate::support::folder_checks::prepared_or_panic;
use crate::support::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    open_runner, sample_heartbeat, test_runtime,
};
use crate::support::test_device::TestDevice;
use crate::support::work_command_properties::work_desk::{
    WORK_CASES, check_on_workspace,
};

const MOST_SLOTS: u32 = 8;
const WORKSPACE_NAME_PATTERN: &str = "[a-z][a-z0-9]{0,8}";
const MOST_SWITCHES: usize = 4;
const DEVICE_NAME: &str = "air-laptop";
const MISSING_KEY_START: &str = "this device holds no key for workspace";
const DART_RUNNER_VIEW_FIELDS: [&str; 5] = [
    "device_name",
    "free_slots",
    "peer_address",
    "peer_address_verified",
    "runner",
];

fn send_heartbeat(
    prepared: &PreparedWorkspace,
    slots_total: u32,
    slots_busy: u32,
) -> Result<(), String> {
    let runner = open_runner(prepared)?;
    send_runner_heartbeat(&runner, slots_total, slots_busy)
}

fn send_runner_heartbeat(
    runner: &NodeRunnerServer,
    slots_total: u32,
    slots_busy: u32,
) -> Result<(), String> {
    let runtime = test_runtime()?;
    let heartbeat = HeartbeatRequest {
        slots_total,
        slots_busy,
        ..sample_heartbeat()
    };
    runtime
        .block_on(runner.send_heartbeat(&heartbeat))
        .map_err(describe)?;
    Ok(())
}

fn list_runners(
    device: &TestDevice,
    workspace_id: &str,
) -> Result<Value, String> {
    device.run(&json!({
        "command": "list_runners",
        "workspace_id": workspace_id,
    }))
}

fn list_runner_ids(
    device: &TestDevice,
    workspace_id: &str,
) -> Result<BTreeSet<String>, String> {
    let view = list_runners(device, workspace_id)?;
    let mut runner_ids = BTreeSet::new();
    for runner_view in view["runners"].as_array().into_iter().flatten() {
        let runner_id = &runner_view["runner"]["device_id"];
        runner_ids.insert(runner_id.as_str().unwrap_or_default().to_owned());
    }
    Ok(runner_ids)
}

#[test]
fn test_build_runners_view_property_free_slots_are_total_minus_busy() {
    let cases = (0..=MOST_SLOTS)
        .prop_flat_map(|slots_total| (Just(slots_total), 0..=slots_total));
    check_on_workspace(&cases, |prepared, (slots_total, slots_busy)| {
        send_heartbeat(prepared, slots_total, slots_busy).map_err(fail)?;

        let view = list_runners(&prepared.device, &prepared.workspace_id)
            .map_err(fail)?;

        let free_slots = slots_total - slots_busy;
        prop_assert_eq!(&view["runners"][0]["free_slots"], &json!(free_slots));
        prop_assert_eq!(&view["summary"]["runner_count"], &json!(1));
        prop_assert_eq!(&view["summary"]["online_count"], &json!(1));
        prop_assert_eq!(
            &view["summary"]["free_slot_count"],
            &json!(free_slots)
        );
        let slot_word = if free_slots == 1 { "slot" } else { "slots" };
        let expected_text =
            format!("1 of 1 online · {free_slots} free {slot_word}");
        prop_assert_eq!(&view["summary_text"], &json!(expected_text));
        Ok(())
    });
}

#[test]
fn test_build_runners_view_property_an_unknown_workspace_is_refused() {
    check_on_workspace(
        &uuid_text_strategy(),
        |prepared, unknown_workspace| {
            send_heartbeat(prepared, MOST_SLOTS, 0).map_err(fail)?;

            let problem = read_problem(list_runners(
                &prepared.device,
                &unknown_workspace,
            ));

            prop_assert_eq!(
                problem,
                format!("{MISSING_KEY_START} {unknown_workspace}")
            );
            Ok(())
        },
    );
}

#[test]
fn test_build_runners_view_property_each_view_names_its_device() {
    check_on_workspace(&(1..=MOST_SLOTS), |prepared, slots_total| {
        send_heartbeat(prepared, slots_total, 0).map_err(fail)?;
        let own_device_id =
            read_own_device_id(&prepared.device).map_err(fail)?;

        let view = list_runners(&prepared.device, &prepared.workspace_id)
            .map_err(fail)?;

        let runner_views =
            view["runners"].as_array().cloned().unwrap_or_default();
        prop_assert_eq!(runner_views.len(), 1);
        let runner_view = &runner_views[0];
        prop_assert_eq!(
            list_object_keys(runner_view),
            DART_RUNNER_VIEW_FIELDS
        );
        prop_assert_eq!(&runner_view["device_name"], DEVICE_NAME);
        prop_assert_eq!(
            &runner_view["runner"]["device_id"],
            &json!(own_device_id)
        );
        prop_assert!(runner_view["peer_address_verified"].is_boolean());
        Ok(())
    });
}

#[test]
fn test_build_runners_view_property_runners_of_other_workspaces_stay_out() {
    let prepared = prepared_or_panic();
    let paired = pair_separate_runner(&prepared);
    let Ok(separate) = paired else {
        panic!("a second runner joins: {paired:?}");
    };
    let separate_id = separate.identity.device_id().0;
    let device = &prepared.device;
    let mut runner = TestRunner::new(Config::with_cases(WORK_CASES));

    let outcome = runner.run(&WORKSPACE_NAME_PATTERN, |workspace_name| {
        send_heartbeat(&prepared, MOST_SLOTS, 0).map_err(fail)?;
        send_runner_heartbeat(&separate.server, MOST_SLOTS, 0)
            .map_err(fail)?;
        let own_id = read_own_device_id(device).map_err(fail)?;
        let other_workspace_id =
            create_workspace(device, &workspace_name).map_err(fail)?;

        let joined_ids =
            list_runner_ids(device, &prepared.workspace_id).map_err(fail)?;
        let other_ids =
            list_runner_ids(device, &other_workspace_id).map_err(fail)?;

        let both_ids = BTreeSet::from([own_id.clone(), separate_id.clone()]);
        prop_assert_eq!(joined_ids, both_ids);
        prop_assert_eq!(other_ids, BTreeSet::from([own_id]));
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}

#[test]
fn test_handle_runner_command_property_the_last_pause_or_resume_wins() {
    let cases = vec(any::<bool>(), 1..=MOST_SWITCHES);
    check_on_workspace(&cases, |prepared, switches| {
        send_heartbeat(prepared, MOST_SLOTS, 0).map_err(fail)?;
        let device = &prepared.device;
        let own_device_id = read_own_device_id(device).map_err(fail)?;

        for is_accepting in &switches {
            let command_name = if *is_accepting {
                "resume_runner"
            } else {
                "pause_runner"
            };
            let switched = device.run(&json!({
                "command": command_name,
                "device_id": own_device_id,
            }));
            prop_assert_eq!(switched, Ok(Value::Null));
            let view =
                list_runners(device, &prepared.workspace_id).map_err(fail)?;
            let accepting =
                &view["runners"][0]["runner"]["accepting_new_runs"];
            prop_assert_eq!(accepting, &json!(is_accepting));
        }
        Ok(())
    });
}

#[test]
fn test_handle_runner_command_property_offers_only_with_settings() {
    check_on_workspace(&(0..=MOST_SLOTS), |prepared, slots_total| {
        send_heartbeat(prepared, slots_total, 0).map_err(fail)?;

        let view = list_runners(&prepared.device, &prepared.workspace_id)
            .map_err(fail)?;

        prop_assert_eq!(&view["this_device_settings"], &Value::Null);
        prop_assert_eq!(&view["this_device_offers"], &Value::Null);
        let field_count = view.as_object().map_or(0, serde_json::Map::len);
        prop_assert_eq!(field_count, 6);
        Ok(())
    });
}

#[test]
fn test_handle_runner_command_property_an_unknown_runner_is_refused() {
    let cases = ("device-[a-z0-9]{6,12}", any::<bool>());
    check_on_workspace(&cases, |prepared, (unknown_device, is_pause)| {
        let command_name = if is_pause {
            "pause_runner"
        } else {
            "resume_runner"
        };

        let problem = read_problem(prepared.device.run(&json!({
            "command": command_name,
            "device_id": unknown_device,
        })));

        prop_assert!(
            problem.starts_with("the app server answered 404"),
            "{}",
            problem
        );
        Ok(())
    });
}
