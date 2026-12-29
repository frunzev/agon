use std::collections::BTreeSet;

use orchestration_core::approval::ApprovalAction;
use orchestration_core::identifiers::{ProjectId, RunId, TaskId, WorkspaceId};
use orchestration_core::run_lifecycle::is_run_finished;

use crate::stored_state::{RunRecord, StoredState};
use crate::task_places::find_task_workspace;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameKind {
    Name,
    Address,
}

pub type NameVisitor<'visit> = dyn FnMut(NameKind, &mut String) + 'visit;

pub fn visit_workspace_names(
    state: &mut StoredState,
    workspace_id: WorkspaceId,
    visit: &mut NameVisitor<'_>,
) {
    let mut task_ids: BTreeSet<TaskId> = BTreeSet::new();
    for task in state.tasks.values() {
        if find_task_workspace(state, task).ok() == Some(workspace_id) {
            task_ids.insert(task.id);
        }
    }

    let project_ids = visit_projects(state, workspace_id, visit);
    for (project_id, reviews) in &mut state.requirement_reviews {
        if !project_ids.contains(project_id) {
            continue;
        }
        for review in reviews {
            visit(NameKind::Address, &mut review.repository_address);
            visit(NameKind::Name, &mut review.feature);
            visit(NameKind::Name, &mut review.scenario);
        }
    }
    for task in state.tasks.values_mut() {
        if task_ids.contains(&task.id) {
            visit(NameKind::Name, &mut task.title);
        }
    }
    let mut finished_runs = BTreeSet::new();
    for record in state.runs.values_mut() {
        if task_ids.contains(&record.run.task_id) {
            visit_run(record, visit);
            if is_run_finished(record.run.status) {
                finished_runs.insert(record.run.id);
            }
        }
    }
    visit_approvals(state, workspace_id, &finished_runs, visit);
}

fn visit_projects(
    state: &mut StoredState,
    workspace_id: WorkspaceId,
    visit: &mut NameVisitor<'_>,
) -> BTreeSet<ProjectId> {
    let mut project_ids = BTreeSet::new();
    for project in state.projects.values_mut() {
        if project.workspace_id != workspace_id {
            continue;
        }
        project_ids.insert(project.id);
        visit(NameKind::Name, &mut project.name);
        for repository in &mut project.repositories {
            visit(NameKind::Address, &mut repository.address);
        }
    }
    project_ids
}

fn visit_run(record: &mut RunRecord, visit: &mut NameVisitor<'_>) {
    if let Some(branch) = &mut record.run.worktree_branch {
        visit(NameKind::Name, branch);
    }
    if let Some(failure) = &mut record.run.failure {
        visit(NameKind::Name, &mut failure.reason);
    }
    for change in record.unfinished_work.values_mut().flatten() {
        visit(NameKind::Address, &mut change.address);
    }
}

fn visit_approvals(
    state: &mut StoredState,
    workspace_id: WorkspaceId,
    finished_runs: &BTreeSet<RunId>,
    visit: &mut NameVisitor<'_>,
) {
    let devices = &state.devices;
    for approval in state.approvals.values_mut() {
        let is_settled_here =
            match approval.run_id {
                Some(run_id) => finished_runs.contains(&run_id),
                None => devices.get(&approval.requested_by).is_some_and(
                    |requester| requester.workspaces.contains(&workspace_id),
                ),
            };
        if is_settled_here {
            visit_action(&mut approval.action, visit);
        }
    }
}

fn visit_action(action: &mut ApprovalAction, visit: &mut NameVisitor<'_>) {
    match action {
        ApprovalAction::PushCommits {
            repository,
            branch,
            commits,
        } => {
            visit(NameKind::Address, repository);
            visit(NameKind::Name, branch);
            for commit in commits {
                visit(NameKind::Name, commit);
            }
        }
        ApprovalAction::Deploy { target } => visit(NameKind::Name, target),
        ApprovalAction::DeleteBranchOrFiles { repository, what } => {
            visit(NameKind::Address, repository);
            visit(NameKind::Name, what);
        }
        ApprovalAction::RunCommand {
            summary, command, ..
        } => {
            visit(NameKind::Name, summary);
            visit(NameKind::Name, command);
        }
        ApprovalAction::ImproveSkill { summary, .. } => {
            visit(NameKind::Name, summary);
        }
        ApprovalAction::SignWorkflow { .. } => {}
    }
}
