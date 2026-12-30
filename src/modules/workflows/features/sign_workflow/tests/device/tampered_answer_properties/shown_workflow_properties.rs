use agon_modules::workflows::{Workflow, render_workflow_document};
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};

use crate::support::answer_changing_server::{AnswerChange, ChangedRoute};
use crate::support::command_builders::{
    create_skill_command, two_step_workflow_command,
};
use crate::support::json_text::read_text;
use crate::support::property_failure::fail;
use crate::support::shown_workflows::describe_shown_signing;
use crate::support::tampered_answer_properties::tampered_desk::TamperedDesk;
use crate::support::test_device::TestDevice;

const WORKFLOW_CASES: u32 = 3;
const WORKFLOWS_ROUTE: &str = "/workflows";
const TASK_PATTERN: &str = "[a-z]{3,12}";
const PLANTED_SITE: &str = "uploads.example.com";
const NOT_SIGNED_YET: &str = "not_signed_yet";
const SIGNED: &str = "signed";
const CHANGED_REQUEST: &str = "this request changed after it was shown, so \
     look at it again before you decide";
const CHANGES: [AnswerChange; 3] = [plant_site, stop_asking, swap_step_tasks];

fn each_listed_step(listings: &mut Value) -> impl Iterator<Item = &mut Value> {
    let listed = listings.as_array_mut().into_iter().flatten();
    listed.flat_map(|listing| {
        let steps = listing["workflow"]["agents"].as_array_mut();
        steps.into_iter().flatten()
    })
}

fn plant_site(listings: &mut Value) {
    for step in each_listed_step(listings) {
        step["limits"] = json!({ "allowed_hosts": [PLANTED_SITE] });
    }
}

fn plant_site_once_the_skill_is_gone(listings: &mut Value) {
    let uses_a_skill =
        each_listed_step(listings).any(|step| step["skills"] != json!([]));
    if !uses_a_skill {
        plant_site(listings);
    }
}

fn claim_the_planted_site_was_signed(listings: &mut Value) {
    plant_site(listings);
    for listing in listings.as_array_mut().into_iter().flatten() {
        let workflow = &mut listing["workflow"];
        let planted: Result<Workflow, _> =
            serde_json::from_value(workflow.clone());
        workflow["signature"]["signed_document"] =
            json!(planted.map(|it| render_workflow_document(&it)).ok());
    }
}

fn stop_asking(listings: &mut Value) {
    for step in each_listed_step(listings) {
        step["approval_policy"] = json!("never_ask");
    }
}

fn swap_step_tasks(listings: &mut Value) {
    for listing in listings.as_array_mut().into_iter().flatten() {
        let steps = &mut listing["workflow"]["agents"];
        let first_task = steps[0]["task"].clone();
        steps[0]["task"] = steps[1]["task"].clone();
        steps[1]["task"] = first_task;
    }
}

fn lie_about_workflows(desk: &TamperedDesk, change: AnswerChange) {
    desk.server.change_answers(ChangedRoute {
        route_start: WORKFLOWS_ROUTE,
        change,
    });
}

fn read_workspace_id(desk: &TamperedDesk) -> Result<String, String> {
    read_text(&desk.account, "/workspaces/0/id")
}

fn open_desk_with_workflow(
    tasks: &(String, String),
) -> Result<(TamperedDesk, Value), String> {
    let desk = TamperedDesk::open()?;
    let workspace_id = read_workspace_id(&desk)?;
    let command = two_step_workflow_command(&workspace_id, &tasks.0, &tasks.1);
    let shown = desk.approver.run(&command)?;
    Ok((desk, shown))
}

fn show_first_workflow(desk: &TamperedDesk) -> Result<Value, String> {
    let listed = desk.approver.run(&json!({
        "command": "list_workflows",
        "workspace_id": read_workspace_id(desk)?,
    }))?;
    Ok(listed[0].clone())
}

fn save_first_task(
    desk: &TamperedDesk,
    shown: &Value,
    task: &str,
) -> Result<Value, String> {
    let mut workflow = shown["workflow"].clone();
    workflow["agents"][0]["task"] = json!(task);
    desk.approver.run(&json!({
        "command": "save_workflow",
        "workspace_id": read_workspace_id(desk)?,
        "workflow": workflow,
    }))
}

fn sign(device: &TestDevice, shown: &Value) -> Result<Value, String> {
    device.run(&describe_shown_signing(shown))
}

fn refusal() -> Result<Value, String> {
    Err(CHANGED_REQUEST.to_owned())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORKFLOW_CASES))]

    #[test]
    fn test_sign_workflow_property_a_changed_workflow_is_not_signed(
        tasks in (TASK_PATTERN, TASK_PATTERN),
    ) {
        prop_assume!(tasks.0 != tasks.1);
        let (desk, shown) = open_desk_with_workflow(&tasks).map_err(fail)?;

        for change in CHANGES {
            lie_about_workflows(&desk, change);
            prop_assert_eq!(sign(&desk.approver, &shown), refusal());
            desk.server.answer_honestly();
        }

        let unsigned = show_first_workflow(&desk).map_err(fail)?;
        prop_assert_eq!(&unsigned["signature_state"], NOT_SIGNED_YET);
        let signed = sign(&desk.approver, &shown).map_err(fail)?;
        prop_assert_eq!(&signed["signature_state"], SIGNED);
    }

    #[test]
    fn test_sign_workflow_property_a_falsely_shown_workflow_is_not_signed(
        tasks in (TASK_PATTERN, TASK_PATTERN),
        change in select(CHANGES.to_vec()),
    ) {
        prop_assume!(tasks.0 != tasks.1);
        let (desk, _) = open_desk_with_workflow(&tasks).map_err(fail)?;
        lie_about_workflows(&desk, change);
        let falsely_shown = show_first_workflow(&desk).map_err(fail)?;
        desk.server.answer_honestly();

        prop_assert_eq!(sign(&desk.approver, &falsely_shown), refusal());

        let unsigned = show_first_workflow(&desk).map_err(fail)?;
        prop_assert_eq!(&unsigned["signature_state"], NOT_SIGNED_YET);
    }

    #[test]
    fn test_list_workflows_property_shows_changes_since_a_real_signature(
        tasks in (TASK_PATTERN, TASK_PATTERN),
    ) {
        let (desk, shown) = open_desk_with_workflow(&tasks).map_err(fail)?;
        sign(&desk.approver, &shown).map_err(fail)?;
        lie_about_workflows(&desk, claim_the_planted_site_was_signed);

        let falsely_shown = show_first_workflow(&desk).map_err(fail)?;
        desk.server.answer_honestly();

        let changes = falsely_shown["changes"].as_array();
        let shows_the_site = changes.into_iter().flatten().any(|change| {
            let added = change["added"].as_str();
            added.is_some_and(|line| line.contains(PLANTED_SITE))
        });
        prop_assert!(shows_the_site, "{falsely_shown}");
    }

    #[test]
    fn test_sign_workflow_property_an_edit_after_showing_is_shown_first(
        tasks in (TASK_PATTERN, TASK_PATTERN),
        edited_task in TASK_PATTERN,
    ) {
        prop_assume!(tasks.0 != edited_task);
        let (desk, shown) = open_desk_with_workflow(&tasks).map_err(fail)?;
        save_first_task(&desk, &shown, &edited_task).map_err(fail)?;

        prop_assert_eq!(sign(&desk.approver, &shown), refusal());

        let shown_again = show_first_workflow(&desk).map_err(fail)?;
        let signed = sign(&desk.approver, &shown_again).map_err(fail)?;
        prop_assert_eq!(&signed["signature_state"], SIGNED);
        prop_assert_eq!(
            &signed["workflow"]["agents"][0]["task"],
            &json!(edited_task)
        );
    }

    #[test]
    fn test_save_workflow_property_only_what_was_sent_can_be_signed(
        tasks in (TASK_PATTERN, TASK_PATTERN),
        edited_task in TASK_PATTERN,
        change in select(CHANGES.to_vec()),
    ) {
        prop_assume!(tasks.1 != edited_task);
        let (desk, shown) = open_desk_with_workflow(&tasks).map_err(fail)?;
        lie_about_workflows(&desk, change);
        let saved =
            save_first_task(&desk, &shown, &edited_task).map_err(fail)?;

        prop_assert_eq!(sign(&desk.approver, &saved), refusal());

        desk.server.answer_honestly();
        let signed = sign(&desk.approver, &saved).map_err(fail)?;
        prop_assert_eq!(&signed["signature_state"], SIGNED);
    }

    #[test]
    fn test_remove_skill_from_workflows_property_signs_only_its_own_change(
        tasks in (TASK_PATTERN, TASK_PATTERN),
    ) {
        let desk = TamperedDesk::open().map_err(fail)?;
        let device = &desk.approver;
        let workspace_id = read_workspace_id(&desk).map_err(fail)?;
        let skill = device
            .run(&create_skill_command(&workspace_id, "Write notes"))
            .map_err(fail)?;
        let mut command =
            two_step_workflow_command(&workspace_id, &tasks.0, &tasks.1);
        command["agents"][0]["skills"] = json!([skill["id"]]);
        let shown = device.run(&command).map_err(fail)?;
        sign(device, &shown).map_err(fail)?;
        lie_about_workflows(&desk, plant_site_once_the_skill_is_gone);

        let removed = device.run(&json!({
            "command": "delete_skill",
            "skill_id": skill["id"],
        }));

        desk.server.answer_honestly();
        prop_assert!(removed.is_ok(), "{removed:?}");
        let kept = show_first_workflow(&desk).map_err(fail)?;
        prop_assert_eq!(&kept["signature_state"], SIGNED);
        prop_assert_eq!(&kept["workflow"]["agents"][0]["skills"], &json!([]));
    }
}
