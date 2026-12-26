use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::command_builders::{
    PreparedWorkspace, create_skill_command, create_workflow_command,
};
use crate::support::entity_strategies::secret_text_strategy;
use crate::support::prepared_workspace_checks::check_on_prepared_workspace;
use crate::support::test_device::fail;

const CLEANUP_CASES: u32 = 2;
const WORKFLOW_TASK: &str = "plan the release";
const CHANGED_TASK: &str = "plan the release, then tell me";

#[derive(Debug)]
struct UsedSkill {
    skill_id: Value,
    signed: Value,
}

fn create_skill(
    prepared: &PreparedWorkspace,
    instructions: &str,
) -> Result<Value, String> {
    let command = create_skill_command(&prepared.workspace_id, instructions);
    let created = prepared.device.run(&command)?;
    Ok(created["id"].clone())
}

fn create_signed_workflow_using(
    prepared: &PreparedWorkspace,
    skill_id: &Value,
) -> Result<Value, String> {
    let mut command =
        create_workflow_command(&prepared.workspace_id, WORKFLOW_TASK);
    command["agents"][0]["skills"] = json!([skill_id]);
    let created = prepared.device.run(&command)?;
    prepared.device.run(&json!({
        "command": "sign_workflow",
        "workflow_id": created["workflow"]["id"],
    }))
}

fn save_unsigned_change(
    prepared: &PreparedWorkspace,
    signed: &Value,
) -> Result<Value, String> {
    let mut changed_workflow = signed["workflow"].clone();
    changed_workflow["agents"][0]["task"] = json!(CHANGED_TASK);
    prepared.device.run(&json!({
        "command": "save_workflow",
        "workspace_id": prepared.workspace_id,
        "workflow": changed_workflow,
    }))
}

fn delete_skill(
    prepared: &PreparedWorkspace,
    skill_id: &Value,
) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "delete_skill",
        "skill_id": skill_id,
    }))
}

fn find_listed_workflow(
    prepared: &PreparedWorkspace,
    workflow_id: &Value,
) -> Result<Value, String> {
    let workflows = prepared.device.run(&json!({
        "command": "list_workflows",
        "workspace_id": prepared.workspace_id,
    }))?;
    let entries = workflows.as_array().cloned().unwrap_or_default();
    entries
        .into_iter()
        .find(|entry| &entry["workflow"]["id"] == workflow_id)
        .ok_or_else(|| "the workflow is not listed".to_string())
}

fn create_used_skill(
    prepared: &PreparedWorkspace,
    instructions: &str,
) -> Result<UsedSkill, String> {
    let skill_id = create_skill(prepared, instructions)?;
    let signed = create_signed_workflow_using(prepared, &skill_id)?;
    Ok(UsedSkill { skill_id, signed })
}

fn read_workflow_after_deleting(
    prepared: &PreparedWorkspace,
    used_skill: &UsedSkill,
) -> Result<Value, String> {
    delete_skill(prepared, &used_skill.skill_id)?;
    find_listed_workflow(prepared, &used_skill.signed["workflow"]["id"])
}

#[test]
fn test_delete_skill_property_signed_workflows_drop_it_and_stay_signed() {
    let instruction_texts = secret_text_strategy();

    check_on_prepared_workspace(
        CLEANUP_CASES,
        &instruction_texts,
        |prepared, instructions| {
            let used_skill =
                create_used_skill(prepared, &instructions).map_err(fail)?;

            let listed = read_workflow_after_deleting(prepared, &used_skill)
                .map_err(fail)?;

            let skills_left = &listed["workflow"]["agents"][0]["skills"];
            prop_assert_eq!(skills_left, &json!([]));
            prop_assert_eq!(&listed["signature_state"], "signed");
            Ok(())
        },
    );
}

#[test]
fn test_delete_skill_property_unsigned_changes_are_never_signed_for_you() {
    let instruction_texts = secret_text_strategy();

    check_on_prepared_workspace(
        CLEANUP_CASES,
        &instruction_texts,
        |prepared, instructions| {
            let used_skill =
                create_used_skill(prepared, &instructions).map_err(fail)?;
            save_unsigned_change(prepared, &used_skill.signed)
                .map_err(fail)?;

            let listed = read_workflow_after_deleting(prepared, &used_skill)
                .map_err(fail)?;

            let agent = &listed["workflow"]["agents"][0];
            prop_assert_eq!(&agent["skills"], &json!([]));
            prop_assert_eq!(&agent["task"], CHANGED_TASK);
            prop_assert_eq!(&listed["signature_state"], "changed_not_signed");
            Ok(())
        },
    );
}
