use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::fleet_text::read_text;
use crate::runners_steps::captured;
use crate::skills_world::SkillsWorld;
use crate::task_agents::{ASKING_POLICY, RUNNER_ROLE};

const TASK_TITLE: &str = "Tidy the notes";
const RUNNER_NAME: &str = "mini";
const REMEDY: &str = "save it again";

fn enter_workspace(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
) -> Result<(), String> {
    let entered_name = captured(captures, 0)?;
    for (name, workspace_id) in world.known_workspaces.clone() {
        if name == entered_name {
            world.fleet()?.workspace_id = workspace_id;
            return Ok(());
        }
    }
    Err(format!("no workspace is named {entered_name}"))
}

fn start_agent_in_one_workspace(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    enter_workspace(world, captures)?;
    world.start_agent()
}

fn start_task_in_one_workspace(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    enter_workspace(world, captures)?;
    let agents = &mut world.agents;
    agents.save_task(TASK_TITLE, &json!(ASKING_POLICY))?;
    agents.queue_run(TASK_TITLE)?;
    agents.pair_ready_runner(RUNNER_NAME, RUNNER_ROLE)
}

fn propose_from_one_workspace(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    enter_workspace(world, captures)?;
    world.propose_new_instructions(&captured(captures, 1)?)
}

fn check_task_names_skill(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = world.agents.wait_for_run_status(TASK_TITLE, "failed")?;
    let reason = read_text(&run, "/failure/reason")?;
    let is_helpful =
        reason.contains(&captured(captures, 0)?) && reason.contains(REMEDY);
    if !is_helpful {
        return Err(format!("the task only says {reason}"));
    }
    Ok(())
}

pub const SKILL_WORKSPACE_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "an agent starts on a runner that works only in {string}",
        handler: start_agent_in_one_workspace,
    },
    StepDefinition {
        pattern: "a task starts on a runner that works only in {string}",
        handler: start_task_in_one_workspace,
    },
    StepDefinition {
        pattern: concat!(
            "an agent on a runner that works only in {string} proposes ",
            "new instructions for {string}",
        ),
        handler: propose_from_one_workspace,
    },
    StepDefinition {
        pattern: "the task says to save the skill {string} again",
        handler: check_task_names_skill,
    },
];
