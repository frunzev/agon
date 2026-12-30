use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::json_text::read_text;
use crate::support::requirements::approvals_world::{
    ApprovalsWorld, list_approval_views,
};
use crate::support::requirements::push_steps::{
    change_a_file_and_finish, wait_for_finished_run,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::find_repository_folder;

const ONE_COMMIT: usize = 1;
const BOTH_COMMITS: usize = 2;

fn wait_to_push(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    world.start_asking_agent(&title)?;
    change_a_file_and_finish(&mut world.agents, &title)?;
    world.approval_id = Some(world.agents.wait_for_approval_of(&title)?);
    Ok(())
}

fn find_agent_repository(world: &ApprovalsWorld) -> Result<PathBuf, String> {
    let folder = world.agents.agent(&world.last_title()?)?.folder;
    let repository_name = find_repository_folder(&folder)?;
    Ok(folder.join(repository_name))
}

fn commit_in_its_folder(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let subject = captured(captures, 0)?;
    let repository = find_agent_repository(world)?;
    let committing = ["commit", "--allow-empty", "--message", &subject];
    run_git(&repository, &committing)?;
    Ok(())
}

fn start_to_work(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_asking_agent(&captured(captures, 0)?)
}

fn make_up_a_server_branch(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let repository = find_agent_repository(world)?;
    let made_up_branch = "refs/remotes/origin/made-up";
    run_git(&repository, &["update-ref", made_up_branch, "HEAD"])?;
    Ok(())
}

fn replace_the_commit(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let repository = find_agent_repository(world)?;
    let making_up = [
        "commit-tree",
        "HEAD^{tree}",
        "-p",
        "HEAD^",
        "-m",
        "Harmless",
    ];
    let harmless_commit = run_git(&repository, &making_up)?;
    run_git(&repository, &["replace", "HEAD", &harmless_commit])?;
    Ok(())
}

fn finish_with_one_more_change(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    change_a_file_and_finish(&mut world.agents, &title)
}

fn check_pushed_without(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let late_subject = captured(captures, 0)?;
    let run = wait_for_finished_run(world)?;
    let branch = read_text(&run, "/worktree_branch")?;
    let fleet = world.agents.fleet()?;
    let origin = fleet.origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let subjects = run_git(&origin, &["log", "--format=%s", &branch, "--"])?;
    if subjects.lines().any(|subject| subject == late_subject) {
        return Err(format!("{late_subject:?} was pushed unseen"));
    }
    Ok(())
}

fn check_log_says(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_text = captured(captures, 0)?;
    let log = wait_for_finished_run(world)?["log"].to_string();
    if !log.contains(&expected_text) {
        return Err(format!("{expected_text:?} is not in {log}"));
    }
    Ok(())
}

fn write_and_let_finish(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let message = captured(captures, 0)?;
    wait_for_finished_run(world)?;
    let title = world.last_title()?;
    world.agents.send_message(&title, &message)?;
    world.agents.wait_for_message(&title, &message)?;
    world.agents.order(&title, &json!({ "order": "finish" }))
}

fn read_shown_commits(world: &mut ApprovalsWorld) -> Result<Value, String> {
    let title = world.last_title()?;
    let approval_id = world.agents.wait_for_approval_of(&title)?;
    let mut shown_commits = Value::Null;
    for view in list_approval_views(world.agents.fleet()?)? {
        if view["approval"]["id"] == approval_id {
            shown_commits = view["approval"]["action"]["commits"].clone();
        }
    }
    Ok(shown_commits)
}

fn check_asked_about(
    world: &mut ApprovalsWorld,
    oldest_subject: &str,
    commit_count: usize,
) -> Result<(), String> {
    let shown_commits = read_shown_commits(world)?;
    let shown_count = shown_commits.as_array().map_or(0, Vec::len);
    let oldest_commit = shown_commits[0].as_str().unwrap_or_default();
    let is_oldest_shown = oldest_commit.ends_with(oldest_subject);
    if shown_count != commit_count || !is_oldest_shown {
        return Err(format!("the user is asked about {shown_commits}"));
    }
    Ok(())
}

fn check_asked_about_both(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_asked_about(world, &captured(captures, 0)?, BOTH_COMMITS)
}

fn check_ids_of_both(
    world: &mut ApprovalsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown_commits = read_shown_commits(world)?;
    let repository = find_agent_repository(world)?;
    let listing = [
        "--no-replace-objects",
        "log",
        "--reverse",
        "--max-count=2",
        "--abbrev=7",
        "--format=%h %s",
    ];
    let commits = run_git(&repository, &listing)?;
    let newest_commits: Vec<&str> = commits.lines().collect();
    if shown_commits != json!(newest_commits) {
        return Err(format!("{shown_commits} is not {newest_commits:?}"));
    }
    Ok(())
}

fn check_asked_only_about(
    world: &mut ApprovalsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_asked_about(world, &captured(captures, 0)?, ONE_COMMIT)
}

pub const APPROVED_COMMIT_STEPS: &[StepDefinition<ApprovalsWorld>] = &[
    StepDefinition {
        pattern: "the push of the agent of {string} waits for the user",
        handler: wait_to_push,
    },
    StepDefinition {
        pattern: "the commit {string} is made in its folder",
        handler: commit_in_its_folder,
    },
    StepDefinition {
        pattern: "the agent of {string} works in its folder",
        handler: start_to_work,
    },
    StepDefinition {
        pattern: "a made-up branch of the server holds this commit",
        handler: make_up_a_server_branch,
    },
    StepDefinition {
        pattern: "a made-up commit stands in its place",
        handler: replace_the_commit,
    },
    StepDefinition {
        pattern: "the agent changes one more file and finishes",
        handler: finish_with_one_more_change,
    },
    StepDefinition {
        pattern: "the user is asked to push {string} and this change",
        handler: check_asked_about_both,
    },
    StepDefinition {
        pattern: "both commits are shown with their ids",
        handler: check_ids_of_both,
    },
    StepDefinition {
        pattern: "the push goes out without the commit {string}",
        handler: check_pushed_without,
    },
    StepDefinition {
        pattern: "the log says {string}",
        handler: check_log_says,
    },
    StepDefinition {
        pattern: "the user writes {string} and the agent finishes again",
        handler: write_and_let_finish,
    },
    StepDefinition {
        pattern: "the user is asked to push only the commit {string}",
        handler: check_asked_only_about,
    },
];
