use proptest::prelude::*;
use serde_json::{Value, json};

use crate::command_handler_properties::handler_desk::read_problem;
use crate::sealing_properties::workflow_signature_properties::{
    CHANGED_NOT_SIGNED, SIGNED, revoke, sign_on_joined_device,
};
use crate::sealing_properties::workflow_view_properties::step_task_strategy;
use crate::support::command_builders::PreparedWorkspace;
use crate::support::test_device::fail;
use crate::work_command_properties::work_desk::check_on_workspace;
use crate::work_command_properties::workflow_desk::{
    find_workflow_view, run_on_workflow, save_workflow,
};

const DISCARD_COMMAND: &str = "discard_workflow_change";
const SIGN_COMMAND: &str = "sign_workflow";
const SIGN_AGAIN_WORD: &str = "sign";

fn change_plan_task(
    prepared: &PreparedWorkspace,
    workflow_id: &Value,
    changed_task: &str,
) -> Result<Value, String> {
    let listed = find_workflow_view(prepared, workflow_id)?;
    let view = listed.ok_or("the workflow is not listed")?;
    let mut changed_workflow = view["workflow"].clone();
    changed_workflow["agents"][0]["task"] = json!(changed_task);
    save_workflow(prepared, &prepared.workspace_id, &changed_workflow)
}

fn require_view(
    prepared: &PreparedWorkspace,
    workflow_id: &Value,
) -> Result<Value, String> {
    let listed = find_workflow_view(prepared, workflow_id)?;
    listed.ok_or_else(|| "the workflow is not listed".to_owned())
}

#[test]
fn test_discard_workflow_change_property_refuses_a_revoked_signers_version() {
    let cases = (step_task_strategy(), step_task_strategy(), any::<bool>());
    check_on_workspace(
        &cases,
        |prepared, (plan_task, changed_task, is_edited)| {
            prop_assume!(plan_task != changed_task);
            let (_joining_device, joined_id, workflow_id) =
                sign_on_joined_device(prepared, &plan_task).map_err(fail)?;
            revoke(&prepared.device, &joined_id).map_err(fail)?;
            if is_edited {
                change_plan_task(prepared, &workflow_id, &changed_task)
                    .map_err(fail)?;
            }
            let before = require_view(prepared, &workflow_id).map_err(fail)?;

            let problem = read_problem(run_on_workflow(
                &prepared.device,
                DISCARD_COMMAND,
                &workflow_id,
            ));

            let after = require_view(prepared, &workflow_id).map_err(fail)?;
            prop_assert!(problem.contains(SIGN_AGAIN_WORD), "{problem}");
            prop_assert_eq!(&after["signature_state"], CHANGED_NOT_SIGNED);
            prop_assert_eq!(&after["signed_version_runs"], false);
            prop_assert_eq!(after, before);
            Ok(())
        },
    );
}

#[test]
fn test_sign_workflow_property_signs_a_version_its_revoked_signer_left() {
    let cases = (step_task_strategy(), step_task_strategy());
    check_on_workspace(&cases, |prepared, (plan_task, changed_task)| {
        prop_assume!(plan_task != changed_task);
        let (_joining_device, joined_id, workflow_id) =
            sign_on_joined_device(prepared, &plan_task).map_err(fail)?;
        revoke(&prepared.device, &joined_id).map_err(fail)?;
        let refused =
            run_on_workflow(&prepared.device, DISCARD_COMMAND, &workflow_id);

        let signed =
            run_on_workflow(&prepared.device, SIGN_COMMAND, &workflow_id)
                .map_err(fail)?;
        change_plan_task(prepared, &workflow_id, &changed_task)
            .map_err(fail)?;
        let restored =
            run_on_workflow(&prepared.device, DISCARD_COMMAND, &workflow_id)
                .map_err(fail)?;

        let listed = require_view(prepared, &workflow_id).map_err(fail)?;
        prop_assert!(refused.is_err(), "{refused:?}");
        prop_assert_eq!(&signed["signature_state"], SIGNED);
        prop_assert_eq!(&restored["signature_state"], SIGNED);
        prop_assert_eq!(&restored["workflow"], &signed["workflow"]);
        prop_assert_eq!(&listed["signature_state"], SIGNED);
        prop_assert_eq!(&listed["workflow"]["agents"][0]["task"], &plan_task);
        Ok(())
    });
}
