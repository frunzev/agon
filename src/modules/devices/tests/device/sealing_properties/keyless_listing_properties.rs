use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::{
    PreparedWorkspace, create_rule_command,
};
use crate::support::command_handler_properties::handler_desk::{
    create_workspace, read_problem,
};
use crate::support::pairing_steps::pair_into_chosen_workspace;
use crate::support::property_failure::fail;
use crate::support::sealing_properties::workflow_view_properties::step_task_strategy;
use crate::support::shown_workflows::describe_shown_signing;
use crate::support::test_device::{TestDevice, is_defined_reply};
use crate::support::work_command_properties::work_desk::{
    CheckOutcome, check_on_workspace, read_list,
};
use crate::support::work_command_properties::workflow_desk::{
    create_workflow, create_workflow_in, find_workflow_view,
    list_workflow_views,
};

const UNREADABLE_PROBLEM: &str =
    "the sealed text cannot be opened with any workspace key";

#[derive(Debug)]
struct KeylessDevice {
    device: TestDevice,
    workspace_id: String,
    readable_task: String,
    readable_id: Value,
    hidden_id: Value,
}

fn join_without_the_other_key(
    prepared: &PreparedWorkspace,
    readable_task: &str,
    hidden_task: &str,
) -> Result<KeylessDevice, String> {
    let hidden = create_workflow(prepared, hidden_task, "build")?;
    let workspace_id = create_workspace(&prepared.device, "later")?;
    let device = TestDevice::start()?;
    pair_into_chosen_workspace(prepared, &workspace_id, &device)?;
    let readable = create_workflow_in(
        &prepared.device,
        &workspace_id,
        readable_task,
        "build",
    )?;
    Ok(KeylessDevice {
        device,
        workspace_id,
        readable_task: readable_task.to_owned(),
        readable_id: readable["workflow"]["id"].clone(),
        hidden_id: hidden["workflow"]["id"].clone(),
    })
}

fn check_keyless_devices<Check>(check: Check)
where
    Check: Fn(&PreparedWorkspace, &KeylessDevice) -> CheckOutcome,
{
    let cases = (step_task_strategy(), step_task_strategy());
    check_on_workspace(&cases, |prepared, (readable_task, hidden_task)| {
        let keyless =
            join_without_the_other_key(prepared, &readable_task, &hidden_task)
                .map_err(fail)?;
        check(prepared, &keyless)
    });
}

fn list_workflow_ids(
    device: &TestDevice,
    workspace_id: &str,
) -> Result<Vec<Value>, String> {
    let views = list_workflow_views(device, workspace_id)?;
    let mut workflow_ids = Vec::new();
    for view in views {
        workflow_ids.push(view["workflow"]["id"].clone());
    }
    Ok(workflow_ids)
}

#[test]
fn test_handle_workflow_command_property_lists_around_unreadable_workflows() {
    check_keyless_devices(|_prepared, keyless| {
        let joined_ids =
            list_workflow_ids(&keyless.device, &keyless.workspace_id)
                .map_err(fail)?;

        prop_assert!(joined_ids.contains(&keyless.readable_id));
        prop_assert!(!joined_ids.contains(&keyless.hidden_id));
        Ok(())
    });
}

#[test]
fn test_log_left_out_workflow_property_the_listing_keeps_its_shape() {
    check_keyless_devices(|_prepared, keyless| {
        let reply = keyless.device.send(&json!({
            "command": "list_workflows",
            "workspace_id": keyless.workspace_id,
        }));

        prop_assert!(is_defined_reply(&reply), "{}", reply);
        let listed = reply["ok"].as_array().cloned().unwrap_or_default();
        let readable_view = listed
            .iter()
            .find(|view| view["workflow"]["id"] == keyless.readable_id);
        let readable_step_task =
            readable_view.map(|view| &view["workflow"]["agents"][0]["task"]);
        prop_assert_eq!(
            readable_step_task,
            Some(&json!(keyless.readable_task))
        );
        Ok(())
    });
}

#[test]
fn test_log_left_out_workflow_property_the_owner_still_lists_it() {
    check_keyless_devices(|prepared, keyless| {
        list_workflow_ids(&keyless.device, &keyless.workspace_id)
            .map_err(fail)?;

        let owner_ids =
            list_workflow_ids(&prepared.device, &prepared.workspace_id)
                .map_err(fail)?;

        prop_assert!(owner_ids.contains(&keyless.readable_id));
        prop_assert!(owner_ids.contains(&keyless.hidden_id));
        Ok(())
    });
}

#[test]
fn test_log_left_out_workflow_property_direct_use_is_still_refused() {
    check_keyless_devices(|prepared, keyless| {
        let shown = find_workflow_view(prepared, &keyless.hidden_id)
            .map_err(fail)?
            .ok_or_else(|| fail("the owner sees the workflow"))?;

        let problem =
            read_problem(keyless.device.run(&describe_shown_signing(&shown)));

        prop_assert_eq!(problem, UNREADABLE_PROBLEM);
        Ok(())
    });
}

#[test]
fn test_list_rules_in_property_lists_around_unreadable_rules() {
    let cases = (step_task_strategy(), step_task_strategy());
    check_on_workspace(&cases, |prepared, (hidden_details, details)| {
        let owner = &prepared.device;
        let hidden_rule =
            create_rule_command(&prepared.workspace_id, &hidden_details);
        owner.run(&hidden_rule).map_err(fail)?;
        let workspace_id = create_workspace(owner, "later").map_err(fail)?;
        let device = TestDevice::start().map_err(fail)?;
        pair_into_chosen_workspace(prepared, &workspace_id, &device)
            .map_err(fail)?;
        let readable_rule = create_rule_command(&workspace_id, &details);
        owner.run(&readable_rule).map_err(fail)?;

        let listing = device.run(&json!({
            "command": "list_rules",
            "workspace_id": workspace_id,
        }));

        let mut listed_details = Vec::new();
        for rule in read_list(&listing.map_err(fail)?) {
            listed_details.push(rule["details"].clone());
        }
        prop_assert_eq!(listed_details, vec![json!(details)]);
        Ok(())
    });
}
