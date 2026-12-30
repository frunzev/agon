use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::edit_skills::device::requirements::skills_world::{
    KnownProject, SkillsWorld,
};
use crate::support::requirements::runners_steps::captured;

pub fn limit_to(project: &KnownProject) -> Value {
    json!({
        "workspaces": { "kind": "all_workspaces" },
        "projects": { "kind": "only_projects", "projects": [project.id] },
    })
}

pub fn delete_project(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project = world.find_project(&captured(captures, 0)?)?;
    world.fleet()?.run(&json!({
        "command": "delete_project",
        "project_id": project.id,
    }))?;
    Ok(())
}

pub fn check_still_listed(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.find_skill(&captured(captures, 0)?)?;
    Ok(())
}

pub fn limit_skill(
    world: &mut SkillsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let skill = world.find_skill(&captured(captures, 0)?)?;
    let project = world.find_project(&captured(captures, 1)?)?;
    world.fleet()?.run(&json!({
        "command": "update_skill",
        "workspace_id": project.workspace_id,
        "skill_id": skill["id"],
        "name": skill["name"],
        "summary": skill["summary"],
        "instructions": skill["instructions"],
        "scope": limit_to(&project),
        "usage": skill["usage"],
        "improvement": skill["improvement"],
    }))?;
    Ok(())
}
