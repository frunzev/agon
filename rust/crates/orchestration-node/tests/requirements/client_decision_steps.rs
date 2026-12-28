use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::approvals_world::{
    APPROVED, ApprovalsWorld, ask_to_push, describe_decision,
    list_approval_views,
};
use crate::runners_steps::captured;

const CLIENT_ROLE: &str = "client";
pub const MAIN_BRANCH: &str = "main";

fn pair_two_clients(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.agents.client_name = Some(captured(captures, 0)?);
    let second_client = captured(captures, 1)?;
    world
        .agents
        .fleet()?
        .pair_machine(&second_client, CLIENT_ROLE)
}

fn ask_to_push_to_branch(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_asking_agent(&title)?;
    let branch = captured(captures, 1)?;
    let approval_id = ask_to_push(&mut world.agents, &title, &branch)?;
    world.approval_id = Some(approval_id);
    Ok(())
}

fn approve_on_client(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let command = describe_decision(&world.approval_id()?, APPROVED);
    let client_name = captured(captures, 0)?;
    world
        .agents
        .fleet()?
        .run_on_machine(&client_name, &command)?;
    Ok(())
}

fn check_shown_as_decided(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    if world.agents.client_name.as_ref() != Some(&client_name) {
        return Err(format!("{client_name} is not the first client"));
    }
    let approval_id = world.approval_id()?;
    let views = list_approval_views(world.agents.fleet()?)?;
    let is_decided = views.iter().any(|view| {
        view["approval"]["id"] == approval_id.as_str()
            && view["approval"]["decision"]["decision"] == APPROVED
            && view["is_waiting"] == false
    });
    if !is_decided {
        return Err(format!("the approvals are {views:?}"));
    }
    Ok(())
}

pub const CLIENT_DECISION_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the clients {string} and {string} are paired",
        handler: pair_two_clients,
    },
    StepDefinition {
        pattern: "the agent of {string} asks to push to {string}",
        handler: ask_to_push_to_branch,
    },
    StepDefinition {
        pattern: "the user approves it on {string}",
        handler: approve_on_client,
    },
    StepDefinition {
        pattern: "{string} shows the approval as decided",
        handler: check_shown_as_decided,
    },
];
