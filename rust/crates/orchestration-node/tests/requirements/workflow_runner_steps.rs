use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::fleet::Fleet;
use crate::fleet_work::CLAUDE_CODE_KIND;
use crate::runners_steps::captured;
use crate::workflow_agent_placing::{
    pair_and_target, wait_for_agent_on_runner,
};
use crate::workflow_requests::read_table_rows;
use crate::workflows_world::WorkflowsWorld;

const AGENT_COLUMNS: [&str; 3] = ["agent", "kind", "runner"];
const SPARE_RUNNER_NAME: &str = "spare-runner";

struct AgentKindName {
    label: &'static str,
    kind: &'static str,
    program: &'static str,
}

const CLAUDE_CODE: AgentKindName = AgentKindName {
    label: "Claude Code",
    kind: CLAUDE_CODE_KIND,
    program: "claude",
};
const CODEX: AgentKindName = AgentKindName {
    label: "Codex",
    kind: "codex",
    program: "codex",
};
const AGENT_KIND_NAMES: [AgentKindName; 2] = [CLAUDE_CODE, CODEX];

fn find_agent_kind(label: &str) -> Result<&'static AgentKindName, String> {
    let found = AGENT_KIND_NAMES
        .iter()
        .find(|kind_name| kind_name.label == label);
    found.ok_or_else(|| format!("no fake agent stands for {label}"))
}

fn runner_with_label(label: &str) -> Value {
    json!({ "kind": "runner_with_labels", "labels": [label] })
}

pub fn allow_every_agent_kind(fleet: &Fleet) -> Result<(), String> {
    fleet.run(&json!({
        "command": "set_protected_files",
        "workspace_id": fleet.workspace_id,
        "patterns": [],
    }))?;
    Ok(())
}

fn create_with_agents(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    let workflow_label = captured(captures, 0)?;
    allow_every_agent_kind(world.fleet()?)?;
    let mut agents = Vec::new();
    for row in read_table_rows(table, &AGENT_COLUMNS)? {
        let [agent_label, kind_label, runner_name] = row.as_slice() else {
            return Err(format!("the agent row {row:?} is not complete"));
        };
        let kind = find_agent_kind(kind_label)?.kind;
        let runs_on = pair_and_target(world, runner_name)?;
        agents.push(world.plan_agent(agent_label, kind, runs_on));
    }
    world.create_signed_workflow(&workflow_label, agents, Vec::new())
}

fn start_task_with_workflow(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_run(&captured(captures, 0)?)?;
    Ok(())
}

fn check_agent_program(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    kind_name: &AgentKindName,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let start = wait_for_agent_on_runner(world, &agent_label, &runner_name)?;
    if start.program != kind_name.program {
        let program = start.program;
        return Err(format!("{agent_label} ran {program} on {runner_name}"));
    }
    Ok(())
}

fn check_runs_claude_code(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_agent_program(world, captures, &CLAUDE_CODE)
}

fn check_runs_codex(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_agent_program(world, captures, &CODEX)
}

fn create_with_needed_label(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let workflow_label = captured(captures, 1)?;
    let runs_on = runner_with_label(&captured(captures, 2)?);
    let agent = world.plan_agent(&agent_label, CLAUDE_CODE_KIND, runs_on);
    world.create_signed_workflow(&workflow_label, vec![agent], Vec::new())
}

fn pair_only_labeled_runner(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let offered_label = captured(captures, 1)?;
    let fleet = world.fleet()?;
    fleet.pair_runner_with_labels(&runner_name, &[offered_label])?;
    fleet.pair_runner_with_labels(SPARE_RUNNER_NAME, &[])
}

fn check_runs_on(
    world: &mut WorkflowsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent_label = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    wait_for_agent_on_runner(world, &agent_label, &runner_name)?;
    Ok(())
}

pub const RUNNER_CHOICE_STEPS: &[StepDefinition<WorkflowsWorld>] = &[
    StepDefinition {
        pattern: "the workflow {string} has the agents:",
        handler: create_with_agents,
    },
    StepDefinition {
        pattern: "the user starts a task with the workflow {string}",
        handler: start_task_with_workflow,
    },
    StepDefinition {
        pattern: "{string} runs Claude Code on {string}",
        handler: check_runs_claude_code,
    },
    StepDefinition {
        pattern: "{string} runs Codex on {string}",
        handler: check_runs_codex,
    },
    StepDefinition {
        pattern: "the agent {string} of the workflow {string} needs {string}",
        handler: create_with_needed_label,
    },
    StepDefinition {
        pattern: "only the runner {string} offers {string}",
        handler: pair_only_labeled_runner,
    },
    StepDefinition {
        pattern: "{string} runs on {string}",
        handler: check_runs_on,
    },
];
