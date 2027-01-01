use std::fs;
use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::git_origin::run_git;
use crate::support::json_text::read_text;
use crate::support::requirements::approvals_world::{
    APPROVED, ApprovalsWorld,
};
use crate::support::requirements::push_steps::{
    CHANGED_FILE, FOLDER_OWNER, wait_for_finished_run,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::find_repository_folder;
use crate::support::shown_approvals::decide_as_shown;

const PROJECT_FOLDER: &str = "projects/api";
const NEXT_TEXT: &str = "the next work";
const EDITED_TEXT: &str = "the edits of the user";
const PLAIN_REASON: &str = "commit them or switch to another branch";
const FAILED: &str = "failed";

fn find_project_folder(world: &mut ApprovalsWorld) -> Result<PathBuf, String> {
    let fleet = world.agents.fleet()?;
    Ok(fleet.runner(FOLDER_OWNER)?.home.path().join(PROJECT_FOLDER))
}

fn read_shown_file(world: &mut ApprovalsWorld) -> Result<String, String> {
    let file = find_project_folder(world)?.join(CHANGED_FILE);
    fs::read_to_string(file).map_err(describe)
}

fn open_branch(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = wait_for_finished_run(world)?;
    let branch = read_text(&run, "/worktree_branch")?;
    let folder = find_project_folder(world)?;
    run_git(&folder, &["switch", "--quiet", &branch])?;
    Ok(())
}

fn edit_a_file(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let file = find_project_folder(world)?.join(CHANGED_FILE);
    fs::write(file, EDITED_TEXT).map_err(describe)
}

fn push_once_more(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    let title = world.last_title()?;
    world.agents.send_message(&title, &message)?;
    world.agents.wait_for_message(&title, &message)?;
    let folder = world.agents.agent(&title)?.folder;
    let path = format!("{}/{CHANGED_FILE}", find_repository_folder(&folder)?);
    let write =
        json!({ "order": "write_file", "path": path, "text": NEXT_TEXT });
    world.agents.order(&title, &write)?;
    world.agents.order(&title, &json!({ "order": "finish" }))?;
    let approval_id = world.agents.wait_for_approval_of(&title)?;
    let fleet = world.agents.fleet()?;
    decide_as_shown(|command| fleet.run(command), &approval_id, APPROVED)?;
    Ok(())
}

fn check_new_work_shown(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_finished_run(world)?;
    let shown = read_shown_file(world)?;
    if shown != NEXT_TEXT {
        return Err(format!("the folder shows {shown:?}"));
    }
    Ok(())
}

fn check_edits_kept(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    world.agents.wait_for_run_status(&title, FAILED)?;
    let shown = read_shown_file(world)?;
    if shown != EDITED_TEXT {
        return Err(format!("the folder shows {shown:?}"));
    }
    Ok(())
}

fn check_plain_reason(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let run = world.agents.wait_for_run_status(&title, FAILED)?;
    if !run.to_string().contains(PLAIN_REASON) {
        return Err(format!("the task says {run}"));
    }
    Ok(())
}

pub const OPEN_BRANCH_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the user opens the branch of the task in this folder",
        handler: open_branch,
    },
    StepDefinition {
        pattern: "the user edits a file there",
        handler: edit_a_file,
    },
    StepDefinition {
        pattern: "the user writes {string} and the next push of the agent \
                  is approved",
        handler: push_once_more,
    },
    StepDefinition {
        pattern: "the folder shows the new work",
        handler: check_new_work_shown,
    },
    StepDefinition {
        pattern: "the edits of the user are still in the folder",
        handler: check_edits_kept,
    },
    StepDefinition {
        pattern: "the task asks the user to commit them or to switch the \
                  branch",
        handler: check_plain_reason,
    },
];
