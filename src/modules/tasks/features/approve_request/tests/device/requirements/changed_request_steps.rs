use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::approvals_world::{
    APPROVED, ApprovalsWorld, ask_to_push,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::shown_approvals::describe_shown_decision;

const LOOK_AGAIN: &str = "look at it again before you decide";

fn look_at_request(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let list = json!({ "command": "list_approvals" });
    world.shown_approvals = Some(world.agents.fleet()?.run(&list)?);
    Ok(())
}

fn change_the_request(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let branch = captured(captures, 0)?;
    let other_id = ask_to_push(&mut world.agents, &title, &branch)?;
    let shown_id = world.approval_id()?;
    let server = &mut world.agents.fleet()?.server;
    server.rewrite_state(|state| {
        let other = state
            .approvals
            .values()
            .find(|approval| approval.id.0.to_string() == other_id);
        let other_action = other.map(|approval| approval.action.clone());
        for approval in state.approvals.values_mut() {
            if approval.id.0.to_string() == shown_id
                && let Some(action) = &other_action
            {
                approval.action = action.clone();
            }
        }
    })
}

fn approve_as_shown(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown = world.shown_approvals.take().ok_or("nothing was shown")?;
    let approval_id = world.approval_id()?;
    let decide = describe_shown_decision(&shown, &approval_id, APPROVED);
    world.decision_outcome = Some(world.agents.fleet()?.run(&decide));
    Ok(())
}

fn check_nothing_approved(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let state = world.agents.fleet()?.server.read_stored_state()?;
    let mut approvals = state.approvals.values();
    if approvals.any(|approval| approval.decision.is_some()) {
        return Err("a request was approved".to_owned());
    }
    Ok(())
}

fn check_told_to_look_again(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match &world.decision_outcome {
        Some(Err(refusal)) if refusal.contains(LOOK_AGAIN) => Ok(()),
        outcome => Err(format!("the decision ended as {outcome:?}")),
    }
}

pub const CHANGED_REQUEST_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the user looks at the request",
        handler: look_at_request,
    },
    StepDefinition {
        pattern: "the request changes to a push to {string}",
        handler: change_the_request,
    },
    StepDefinition {
        pattern: "the user approves the request as it was shown",
        handler: approve_as_shown,
    },
    StepDefinition {
        pattern: "nothing is approved",
        handler: check_nothing_approved,
    },
    StepDefinition {
        pattern: "the user is told to look at the request again",
        handler: check_told_to_look_again,
    },
];
