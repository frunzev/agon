use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_core::run::RunFailure;
use orchestration_runner::runner_server::RunnerServer;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use super::command_builders::{
    PreparedWorkspace, create_task_command, nightly_job_command,
    prepare_workspace,
};
use super::error_description::describe;
use super::json_text::read_text;
use super::runner_access::{
    ClaimedRun, claim_started_task, post_events, sample_heartbeat,
    started_task_command,
};
use super::test_server::TestServer;

const HIDDEN_WORD_PATTERN: &str = "[a-z]{14}";
const DETAILS: &str = "details";

#[derive(Clone, Debug)]
pub struct HiddenNames {
    pub started_title: String,
    pub changed_title: String,
    pub deleted_title: String,
    pub job_title: String,
    pub branch: String,
    pub failure: String,
    pub project: String,
    pub owner: String,
    pub repository: String,
    pub deleted_project: String,
    pub folder: String,
    pub feature: String,
    pub scenario: String,
    pub deployment: String,
}

pub fn hidden_names_strategy() -> impl Strategy<Value = HiddenNames> {
    proptest::array::uniform14(HIDDEN_WORD_PATTERN).prop_map(
        |[
            started_title,
            changed_title,
            deleted_title,
            job_title,
            branch,
            failure,
            project,
            owner,
            repository,
            deleted_project,
            folder,
            feature,
            scenario,
            deployment,
        ]| HiddenNames {
            started_title,
            changed_title,
            deleted_title,
            job_title,
            branch,
            failure,
            project,
            owner,
            repository,
            deleted_project,
            folder,
            feature,
            scenario,
            deployment,
        },
    )
}

pub fn list_words(names: &HiddenNames) -> [&str; 14] {
    [
        &names.started_title,
        &names.changed_title,
        &names.deleted_title,
        &names.job_title,
        &names.branch,
        &names.failure,
        &names.project,
        &names.owner,
        &names.repository,
        &names.deleted_project,
        &names.folder,
        &names.feature,
        &names.scenario,
        &names.deployment,
    ]
}

#[derive(Debug)]
pub struct NamedWork {
    pub claimed: ClaimedRun,
    _folder_parent: TempDir,
}

pub fn use_every_name(names: &HiddenNames) -> Result<NamedWork, String> {
    let prepared = prepare_workspace()?;
    let repository = json!({
        "address": address_of(names),
        "default_branch": "main",
        "agent_access": "push_after_approval",
    });
    let work = json!({
        "command": "create_project",
        "workspace_id": prepared.workspace_id,
        "name": names.project,
        "repositories": [repository],
    });
    let project = prepared.device.run(&work)?;
    let prepared = PreparedWorkspace {
        project_id: read_text(&project, "/id")?,
        ..prepared
    };
    let folder_parent = name_projects(&prepared, names)?;
    let command = titled(
        started_task_command(&prepared, DETAILS),
        &names.started_title,
    );
    let claimed = claim_started_task(prepared, &command)?;
    report_run(&claimed, names)?;
    name_tasks(&claimed, names)?;
    Ok(NamedWork {
        claimed,
        _folder_parent: folder_parent,
    })
}

pub fn address_of(names: &HiddenNames) -> String {
    format!("github.com/{}/{}", names.owner, names.repository)
}

fn titled(mut command: Value, title: &str) -> Value {
    command["task"]["title"] = json!(title);
    command
}

fn name_projects(
    prepared: &PreparedWorkspace,
    names: &HiddenNames,
) -> Result<TempDir, String> {
    let device = &prepared.device;
    let folder_parent = TempDir::new().map_err(describe)?;
    let folder = device.run(&json!({
        "command": "create_local_folder",
        "parent": folder_parent.path(),
        "name": names.folder,
    }))?;
    let dropped = device.run(&json!({
        "command": "create_project",
        "workspace_id": prepared.workspace_id,
        "name": names.deleted_project,
        "repositories": [],
    }))?;
    let dropped_id = read_text(&dropped, "/id")?;
    device.run(&json!({
        "command": "create_repository",
        "project_id": dropped_id,
        "repository": {
            "address": folder["address"],
            "default_branch": folder["default_branch"],
            "agent_access": "push_after_approval",
        },
    }))?;
    device.run(&json!({
        "command": "delete_project",
        "project_id": dropped_id,
    }))?;
    device.run(&json!({
        "command": "set_requirement_review",
        "project_id": prepared.project_id,
        "choice": {
            "repository_address": address_of(names),
            "feature": format!("{}.feature", names.feature),
            "scenario": names.scenario,
            "importance": "high",
            "approved": true,
        },
    }))?;
    device.run(&json!({
        "command": "create_approval",
        "run_id": null,
        "action": { "kind": "deploy", "target": names.deployment },
    }))?;
    Ok(folder_parent)
}

fn report_run(
    claimed: &ClaimedRun,
    names: &HiddenNames,
) -> Result<(), String> {
    let mut heartbeat = sample_heartbeat();
    heartbeat.cached_repositories = vec![address_of(names)];
    claimed
        .runtime
        .block_on(claimed.runner.send_heartbeat(&heartbeat))
        .map_err(describe)?;

    let step_name = claimed.assignment.step_name.clone();
    let created = RunEvent::WorktreeCreated {
        branch: names.branch.clone(),
    };
    let saved = RunEvent::UnfinishedWorkSaved {
        step_name: step_name.clone(),
        changes: vec![RepositoryPatch {
            address: address_of(names),
            patch: DETAILS.to_owned(),
            saved_by: None,
        }],
    };
    let failed = RunEvent::Failed {
        failure: RunFailure {
            step_name,
            runner: None,
            reason: names.failure.clone(),
            retry_runs_on_same_runner: true,
        },
    };
    post_events(claimed, vec![created, saved, failed])
}

fn name_tasks(
    claimed: &ClaimedRun,
    names: &HiddenNames,
) -> Result<(), String> {
    let prepared = &claimed.prepared;
    let device = &prepared.device;
    let new_task = || {
        create_task_command(
            &prepared.workspace_id,
            &prepared.project_id,
            DETAILS,
        )
    };
    let created = device.run(&titled(new_task(), &names.deleted_title))?;
    device.run(&json!({
        "command": "delete_task",
        "task_id": read_text(&created, "/id")?,
    }))?;
    device.run(&titled(nightly_job_command(prepared), &names.job_title))?;

    let mut change = titled(new_task(), &names.changed_title);
    change["command"] = json!("update_task");
    change["task_id"] = json!(claimed.assignment.task.id);
    if let Some(fields) = change.as_object_mut() {
        fields.remove("start");
    }
    device.run(&change)?;
    Ok(())
}

pub fn read_everything(claimed: &ClaimedRun) -> Result<String, String> {
    let workspace_id = &claimed.prepared.workspace_id;
    let project_id = &claimed.prepared.project_id;
    let run_id = claimed.assignment.run.id;
    let mut texts = String::new();
    for command in [
        json!({ "command": "list_tasks", "workspace_id": workspace_id }),
        json!({ "command": "list_jobs", "workspace_id": workspace_id }),
        json!({ "command": "list_projects", "workspace_id": workspace_id }),
        json!({ "command": "list_runners", "workspace_id": workspace_id }),
        json!({
            "command": "list_requirement_reviews",
            "project_id": project_id,
        }),
        json!({ "command": "show_run", "run_id": run_id }),
        json!({ "command": "list_approvals" }),
        json!({ "command": "list_audit" }),
    ] {
        let shown = claimed.prepared.device.run(&command)?;
        texts.push_str(&shown.to_string());
    }
    Ok(texts)
}

pub fn list_known_texts(server: &TestServer) -> Result<Vec<String>, String> {
    let mut known_texts = vec![server.read_stored_state()?];
    for request in server.recorded_requests() {
        let body = String::from_utf8_lossy(&request.body);
        known_texts.push(format!("{} {body}", request.path));
    }
    Ok(known_texts)
}

pub fn list_words_in(text: &str, names: &HiddenNames) -> Vec<String> {
    let mut found = Vec::new();
    for word in list_words(names) {
        if text.contains(word) {
            found.push(word.to_owned());
        }
    }
    found
}
