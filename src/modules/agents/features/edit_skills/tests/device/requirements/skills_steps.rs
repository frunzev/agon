use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::skill_confirmation_steps::SKILL_CONFIRMATION_STEPS;
use super::skill_improvement_steps::SKILL_IMPROVEMENT_STEPS;
use super::skill_meantime_steps::SKILL_MEANTIME_STEPS;
use super::skill_without_project_steps::{
    check_still_listed, delete_project, limit_skill, limit_to,
};
use super::skill_workspace_steps::SKILL_WORKSPACE_STEPS;
use super::skills_world::SkillsWorld;
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::read_agent_starts;
pub use crate::support::requirements::bound_features::SKILLS_FEATURE;
use crate::support::requirements::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::support::requirements::fleet::WORKSPACE_NAME;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::runners_steps::captured;

pub const NEVER_IMPROVED: &str = "never";
const SKILL_HEADING_PREFIX: &str = "## Skill: ";
const PROJECT_SUFFIX: &str = "-skills";

fn create_skill(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.create_skill(&captured(captures, 0)?, NEVER_IMPROVED, None)
}

fn check_saved_instructions(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.check_old_instructions(&captured(captures, 0)?)
}

fn create_two_workspaces(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let first_name = captured(captures, 0)?;
    require_name(&first_name, WORKSPACE_NAME)?;
    let second_name = captured(captures, 1)?;
    let fleet = world.fleet()?;
    let first_id = fleet.workspace_id.clone();
    let second_workspace = fleet.run(&json!({
        "command": "create_workspace",
        "name": second_name,
    }))?;
    let second_id = read_text(&second_workspace, "/id")?;
    world.known_workspaces =
        vec![(first_name, first_id), (second_name, second_id)];
    for (name, workspace_id) in world.known_workspaces.clone() {
        let project_name = format!("{name}{PROJECT_SUFFIX}");
        world.create_named_project(&project_name, &workspace_id)?;
    }
    Ok(())
}

fn check_applies_everywhere(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let named = [captured(captures, 0)?, captured(captures, 1)?];
    for ((known_name, _id), name) in world.known_workspaces.iter().zip(&named)
    {
        require_name(name, known_name)?;
    }
    for project in world.known_projects.clone() {
        if !world.applies_to_project(&project)? {
            return Err(format!("the skill leaves out {}", project.name));
        }
    }
    Ok(())
}

fn create_two_projects(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 0)?, WORKSPACE_NAME)?;
    let workspace_id = world.fleet()?.workspace_id.clone();
    world.create_named_project(&captured(captures, 1)?, &workspace_id)?;
    world.create_named_project(&captured(captures, 2)?, &workspace_id)
}

fn create_limited_skill(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.find_project(&captured(captures, 1)?)?;
    let scope = limit_to(&project);
    world.create_skill(&captured(captures, 0)?, NEVER_IMPROVED, Some(scope))
}

fn check_applies_to_project(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.find_project(&captured(captures, 0)?)?;
    if !world.applies_to_project(&project)? {
        return Err(format!("the skill leaves out {}", project.name));
    }
    Ok(())
}

fn check_leaves_out_project(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.find_project(&captured(captures, 0)?)?;
    if world.applies_to_project(&project)? {
        return Err(format!("the skill applies to {}", project.name));
    }
    Ok(())
}

fn start_agent(
    world: &mut SkillsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_agent()
}

fn check_skill_offered(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let heading = format!("{SKILL_HEADING_PREFIX}{}", captured(captures, 0)?);
    let key = world.read_agent_key()?;
    let starts = read_agent_starts(world.fleet()?.records_folder(), &key)?;
    let is_offered = starts
        .iter()
        .any(|start| start.prompt.lines().any(|line| line == heading));
    if !is_offered {
        return Err(format!("the agent was started with {starts:?}"));
    }
    Ok(())
}

const SKILL_CREATION_STEPS: &[StepDefinition<SkillsWorld>] = &[
    StepDefinition {
        pattern: "the user creates the skill {string} with instructions",
        handler: create_skill,
    },
    StepDefinition {
        pattern: "the user creates the skill {string}",
        handler: create_skill,
    },
    StepDefinition {
        pattern: "the user created the automatic skill {string}",
        handler: create_skill,
    },
    StepDefinition {
        pattern: "the skill {string} is saved with those instructions",
        handler: check_saved_instructions,
    },
    StepDefinition {
        pattern: "the user has the workspaces {string} and {string}",
        handler: create_two_workspaces,
    },
    StepDefinition {
        pattern: "the skill applies to every project in {string} and {string}",
        handler: check_applies_everywhere,
    },
    StepDefinition {
        pattern: concat!(
            "the workspace {string} has the projects {string} and ",
            "{string}",
        ),
        handler: create_two_projects,
    },
    StepDefinition {
        pattern: "the user creates the skill {string} limited to {string}",
        handler: create_limited_skill,
    },
    StepDefinition {
        pattern: "the skill applies to the project {string}",
        handler: check_applies_to_project,
    },
    StepDefinition {
        pattern: "the skill does not apply to the project {string}",
        handler: check_leaves_out_project,
    },
    StepDefinition {
        pattern: "an agent starts a run in a project the skill applies to",
        handler: start_agent,
    },
    StepDefinition {
        pattern: "the agent is offered the skill {string}",
        handler: check_skill_offered,
    },
    StepDefinition {
        pattern: "the user deletes the project {string}",
        handler: delete_project,
    },
    StepDefinition {
        pattern: "the skills list still shows {string}",
        handler: check_still_listed,
    },
    StepDefinition {
        pattern: "the user limits the skill {string} to {string}",
        handler: limit_skill,
    },
];

pub fn list_skill_steps() -> Vec<StepDefinition<SkillsWorld>> {
    join_step_tables(&[
        SKILL_CREATION_STEPS,
        SKILL_CONFIRMATION_STEPS,
        SKILL_IMPROVEMENT_STEPS,
        SKILL_MEANTIME_STEPS,
        SKILL_WORKSPACE_STEPS,
    ])
}

fn run_skill_scenarios(tag: &str) -> Result<(), String> {
    let feature =
        load_requirement_feature(SKILLS_FEATURE).map_err(describe)?;
    let steps = list_skill_steps();
    run_tagged_scenarios(&feature, tag, &steps, SkillsWorld::default)
        .map_err(describe)
}

#[test]
fn skills_server_scenarios_pass() -> Result<(), String> {
    run_skill_scenarios(SERVER_TAG)
}

#[test]
fn skills_runner_scenarios_pass() -> Result<(), String> {
    run_skill_scenarios(RUNNER_TAG)
}
