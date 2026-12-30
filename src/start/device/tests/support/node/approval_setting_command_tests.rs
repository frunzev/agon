use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::{
    create_project_command, create_task_command,
};
use crate::support::folder_checks::prepared_or_panic;
use crate::support::json_text::read_text;
use crate::support::listed_workspace::read_listed_workspace;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const SETTING_CASES: u32 = 2;
const AUTO_WIRE_NAME: &str = "never_ask";
const ASK_ME_WIRE_NAME: &str = "ask_before_risky_actions";

pub(crate) fn approval_choice() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        Just(json!(AUTO_WIRE_NAME)),
        Just(json!(ASK_ME_WIRE_NAME)),
    ]
}

fn approval_policy() -> impl Strategy<Value = &'static str> {
    prop_oneof![Just(AUTO_WIRE_NAME), Just(ASK_ME_WIRE_NAME)]
}

fn listed_workspace_policy(
    device: &TestDevice,
    workspace_id: &str,
) -> Result<Value, String> {
    let workspace = read_listed_workspace(device, workspace_id)?;
    Ok(workspace["approval_policy"].clone())
}

#[test]
fn test_list_workspaces_shows_a_new_workspace_on_auto() {
    let prepared = prepared_or_panic();

    let policy =
        listed_workspace_policy(&prepared.device, &prepared.workspace_id);

    assert_eq!(policy, Ok(json!(AUTO_WIRE_NAME)));
}

#[test]
fn test_create_project_follows_the_workspace_when_no_choice_is_sent() {
    let prepared = prepared_or_panic();

    let project = prepared
        .device
        .run(&create_project_command(&prepared.workspace_id));

    assert_eq!(
        project.map(|created| created["approval_policy"].clone()),
        Ok(Value::Null)
    );
}

#[test]
fn test_change_workspace_approval_policy_property_the_list_shows_it() {
    check_on_prepared_workspace(
        SETTING_CASES,
        &approval_policy(),
        |prepared, policy| {
            let device = &prepared.device;
            let changed = device
                .run(&json!({
                    "command": "change_workspace_approval_policy",
                    "workspace_id": prepared.workspace_id,
                    "approval_policy": policy,
                }))
                .map_err(fail)?;

            let listed =
                listed_workspace_policy(device, &prepared.workspace_id)
                    .map_err(fail)?;
            prop_assert_eq!(&changed["approval_policy"], &json!(policy));
            prop_assert_eq!(&changed["id"], &json!(prepared.workspace_id));
            prop_assert_eq!(listed, json!(policy));
            Ok(())
        },
    );
}

#[test]
fn test_create_project_property_keeps_the_chosen_approval_policy() {
    check_on_prepared_workspace(
        SETTING_CASES,
        &approval_choice(),
        |prepared, choice| {
            let device = &prepared.device;
            let mut command = create_project_command(&prepared.workspace_id);
            command["name"] = json!(format!("shop-{}", choice.is_null()));
            command["approval_policy"] = choice.clone();
            let created = device.run(&command).map_err(fail)?;
            let project_id = read_text(&created, "/id").map_err(fail)?;

            let listed = device
                .run(&json!({
                    "command": "list_projects",
                    "workspace_id": prepared.workspace_id,
                }))
                .map_err(fail)?;
            let stored = listed
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .find(|view| view["project"]["id"] == json!(project_id))
                .map(|view| view["project"]["approval_policy"].clone());
            prop_assert_eq!(&created["approval_policy"], &choice);
            prop_assert_eq!(stored, Some(choice));
            let _removed = device.run(&json!({
                "command": "delete_project",
                "project_id": project_id,
            }));
            Ok(())
        },
    );
}

#[test]
fn test_create_task_property_keeps_the_step_choice() {
    check_on_prepared_workspace(
        SETTING_CASES,
        &approval_choice(),
        |prepared, choice| {
            let device = &prepared.device;
            let mut command = create_task_command(
                &prepared.workspace_id,
                &prepared.project_id,
                "details",
            );
            command["task"]["approval_policy"] = choice.clone();

            let created = device.run(&command).map_err(fail)?;

            prop_assert_eq!(&created["approval_policy"], &choice);
            Ok(())
        },
    );
}
