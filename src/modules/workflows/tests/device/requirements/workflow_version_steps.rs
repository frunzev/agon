use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::approvals_world::{
    NEVER_ASKING_POLICY, list_approval_views,
};
use crate::support::requirements::fleet_work::{CLAUDE_CODE_KIND, show_run};
use crate::support::requirements::fleet_workflows::{
    describe_agent, find_saved_workflow, save_workflow,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::convert_label_to_step_name;
use crate::support::requirements::workflow_requests::any_free_runner;
use crate::support::requirements::workflows_world::WorkflowsWorld;

const CHANGED_STATE: &str = "changed_not_signed";
const ADDED_STEP_POSITION: usize = 1;

fn create_signed_with_step(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step_label = captured(captures, 1)?;
    let agent =
        world.plan_agent(&step_label, CLAUDE_CODE_KIND, any_free_runner());
    let workflow_label = captured(captures, 0)?;
    world.create_signed_workflow(&workflow_label, vec![agent], Vec::new())
}

pub fn read_saved_view(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
) -> Result<Value, String> {
    let fleet = world.fleet()?;
    let name = convert_label_to_step_name(workflow_label);
    find_saved_workflow(fleet, &fleet.workspace_id, &name)
}

fn save_agents(
    world: &mut WorkflowsWorld,
    mut workflow: Value,
    agents: Vec<Value>,
) -> Result<(), String> {
    workflow["agents"] = Value::Array(agents);
    let fleet = world.fleet()?;
    save_workflow(fleet, &fleet.workspace_id, &workflow)
}

fn read_agents(workflow: &Value) -> Result<Vec<Value>, String> {
    let agents = workflow["agents"].as_array().cloned();
    agents.ok_or_else(|| "the workflow has no agents".to_owned())
}

fn add_step_unsigned(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step_label = captured(captures, 0)?;
    let added =
        world.plan_agent(&step_label, CLAUDE_CODE_KIND, any_free_runner());
    let view = read_saved_view(world, &captured(captures, 1)?)?;
    let workflow = view["workflow"].clone();
    let mut agents = read_agents(&workflow)?;
    let added_step =
        describe_agent(ADDED_STEP_POSITION, &added, NEVER_ASKING_POLICY);
    agents.push(added_step);
    save_agents(world, workflow, agents)
}

fn sign_change(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.sign_again(&captured(captures, 0)?)
}

fn check_run_steps(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut labels = captures.texts.clone();
    if labels.is_empty() {
        return Err("the step names no workflow".into());
    }
    let run_id = world.start_run(&labels.remove(0))?;
    let run = show_run(world.fleet()?, &run_id)?;
    let steps = run["steps"].as_array().cloned().unwrap_or_default();
    let mut shown_names = Vec::new();
    for step in steps {
        shown_names.push(step["name"].clone());
    }
    let mut expected_names = Vec::new();
    for label in labels {
        expected_names.push(json!(convert_label_to_step_name(&label)));
    }
    if shown_names != expected_names {
        return Err(format!("the run has the steps {shown_names:?}"));
    }
    Ok(())
}

fn allow_site(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let step_name = convert_label_to_step_name(&captured(captures, 0)?);
    let view = read_saved_view(world, &captured(captures, 1)?)?;
    let site = captured(captures, 2)?;
    let workflow = view["workflow"].clone();
    let mut agents = read_agents(&workflow)?;
    for agent in &mut agents {
        if agent["name"] == step_name {
            agent["limits"] = json!({ "allowed_hosts": [&site] });
        }
    }
    save_agents(world, workflow, agents)
}

fn check_waits_for_signature(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let view = read_saved_view(world, &captured(captures, 0)?)?;
    if view["signature_state"] != CHANGED_STATE {
        return Err(format!("its state is {}", view["signature_state"]));
    }
    if view["signed_version_runs"] != true {
        return Err("the signed version no longer runs".into());
    }
    Ok(())
}

fn check_change_adds_site(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let view = read_saved_view(world, &captured(captures, 0)?)?;
    let site = captured(captures, 1)?;
    let changes = view["changes"].as_array().cloned().unwrap_or_default();
    let adds_site = changes.iter().any(|change| {
        let added_line = change["added"].as_str().unwrap_or_default();
        added_line.contains("egress: ") && added_line.contains(&site)
    });
    if !adds_site {
        return Err(format!("the change is {changes:?}"));
    }
    Ok(())
}

fn discard_change(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let view = read_saved_view(world, &captured(captures, 0)?)?;
    world.fleet()?.run(&json!({
        "command": "discard_workflow_change",
        "workflow_id": view["workflow"]["id"],
    }))?;
    Ok(())
}

fn count_signing_requests(
    world: &mut WorkflowsWorld,
    workflow_label: &str,
) -> Result<usize, String> {
    let view = read_saved_view(world, workflow_label)?;
    let approvals = list_approval_views(world.fleet()?)?;
    let requests = approvals.iter().filter(|listed| {
        let action = &listed["approval"]["action"];
        listed["is_waiting"] == true
            && action["workflow_id"] == view["workflow"]["id"]
    });
    Ok(requests.count())
}

fn check_asks_to_sign(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match count_signing_requests(world, &captured(captures, 0)?)? {
        1 => Ok(()),
        count => Err(format!("Approvals asks {count} times")),
    }
}

fn check_no_longer_asks_to_sign(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match count_signing_requests(world, &captured(captures, 0)?)? {
        0 => Ok(()),
        count => Err(format!("Approvals still asks {count} times")),
    }
}

pub const VERSION_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the signed workflow {string} has the step {string}",
        handler: create_signed_with_step,
    },
    StepDefinition {
        pattern: "the step {string} was added to {string} without a signature",
        handler: add_step_unsigned,
    },
    StepDefinition {
        pattern: "the user signs the workflow {string}",
        handler: sign_change,
    },
    StepDefinition {
        pattern: "the run of {string} has only the step {string}",
        handler: check_run_steps,
    },
    StepDefinition {
        pattern: "the run of {string} has the steps {string} and {string}",
        handler: check_run_steps,
    },
    StepDefinition {
        pattern: "the step {string} of {string} gets the site {string}",
        handler: allow_site,
    },
    StepDefinition {
        pattern: "the workflow {string} waits for a signature",
        handler: check_waits_for_signature,
    },
    StepDefinition {
        pattern: "the change of {string} adds the site {string}",
        handler: check_change_adds_site,
    },
    StepDefinition {
        pattern: "the user discards the change of {string}",
        handler: discard_change,
    },
    StepDefinition {
        pattern: "Approvals asks to sign {string}",
        handler: check_asks_to_sign,
    },
    StepDefinition {
        pattern: "Approvals no longer asks to sign {string}",
        handler: check_no_longer_asks_to_sign,
    },
];
