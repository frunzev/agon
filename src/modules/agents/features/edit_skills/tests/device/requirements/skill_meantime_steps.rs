use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use super::skills_world::{NEW_INSTRUCTIONS, SkillsWorld};
use crate::support::requirements::runners_steps::captured;

fn start_agent(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_agent()
}

fn change_instructions(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.change_instructions(&captured(captures, 0)?)
}

fn propose_while_working(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    world.propose_while_working(&name, NEW_INSTRUCTIONS)
}

fn check_user_instructions(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_user_instructions(&captured(captures, 0)?)
}

pub const SKILL_MEANTIME_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "an agent works on a task",
        handler: start_agent,
    },
    StepDefinition {
        pattern: "the user changes the instructions of {string}",
        handler: change_instructions,
    },
    StepDefinition {
        pattern: "that agent proposes new instructions for {string}",
        handler: propose_while_working,
    },
    StepDefinition {
        pattern: "{string} keeps the instructions of the user",
        handler: check_user_instructions,
    },
];
