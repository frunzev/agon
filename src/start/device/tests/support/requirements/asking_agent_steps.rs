use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::requirements::agent_choice_names::find_agent_program;
use crate::support::requirements::approvals_world::{
    ApprovalsWorld, NEVER_ASKING_POLICY,
};
use crate::support::requirements::fleet_work::CLAUDE_CODE_KIND;
use crate::support::requirements::fleet_workflows::{
    WorkflowAgentPlan, WorkflowPlan, all_workspaces, create_workflow,
    sign_workflow,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::ASKING_POLICY;

const WORKFLOW_NAME: &str = "release";
const STEP_NAME: &str = "ship";

fn set_agent_kind_to_ask(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = find_agent_program(&captured(captures, 1)?)?.kind;
    world.agents.agent_kind = Some(kind.to_owned());
    world.save_task(&captured(captures, 0)?, ASKING_POLICY)
}

fn set_only_step_to_ask(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let step = WorkflowAgentPlan {
        name: STEP_NAME.to_owned(),
        agent_key: world.agents.next_agent_key(),
        kind: CLAUDE_CODE_KIND.to_owned(),
        runs_on: json!({ "kind": "any_free_runner" }),
        limits: json!({}),
    };
    let fleet = world.agents.fleet()?;
    fleet.approval_policy = ASKING_POLICY;
    let workflow_id = create_workflow(
        fleet,
        &WorkflowPlan {
            workspace_id: &fleet.workspace_id,
            name: WORKFLOW_NAME,
            availability: all_workspaces(),
            agents: &[step],
            connections: Vec::new(),
        },
    )?;
    sign_workflow(fleet, &workflow_id)?;

    let doer = json!({ "kind": "workflow", "workflow_id": workflow_id });
    let never_asking = json!(NEVER_ASKING_POLICY);
    world
        .agents
        .save_task_done_by(&title, &never_asking, &doer)?;
    world.last_title = Some(title);
    Ok(())
}

fn check_approval_asked(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.wait_for_approval_of(&title)?;
    Ok(())
}

pub const ASKING_AGENT_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the task {string} of a {string} agent is set to ask",
        handler: set_agent_kind_to_ask,
    },
    StepDefinition {
        pattern: "the task {string} is set to never ask but its workflow's \
                  step to ask",
        handler: set_only_step_to_ask,
    },
    StepDefinition {
        pattern: "an approval is asked for",
        handler: check_approval_asked,
    },
];
