use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::edit_skills::device::requirements::skills_world::SkillsWorld;
use crate::support::requirements::runners_steps::captured;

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

fn propose_from_one_workspace(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    enter_workspace(world, captures)?;
    world.propose_new_instructions(&captured(captures, 1)?)
}

pub const SKILL_WORKSPACE_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "an agent starts on a runner that works only in {string}",
        handler: start_agent_in_one_workspace,
    },
    StepDefinition {
        pattern: concat!(
            "an agent on a runner that works only in {string} proposes ",
            "new instructions for {string}",
        ),
        handler: propose_from_one_workspace,
    },
];
