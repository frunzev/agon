use std::collections::BTreeSet;

use agon_shared::changes::ChangeTopic;
use agon_shared::ids::{ProjectId, TaskId, WorkspaceId};
use orchestration_core::task::TaskPlace;

use crate::events::append_notification;
use crate::scope_cleanup::{
    forget_workspace_in_scopes, remove_library_seen_in_no_workspace,
};
use crate::stored_state::StoredState;
use crate::work_removal::{
    announce_removed_work, has_unfinished_run, list_project_tasks,
    remove_projects_with_work, remove_tasks_with_runs,
};
use crate::workflow_deletion::remove_workflows_seen_in_no_workspace;

pub fn has_running_task_in(
    state: &StoredState,
    workspace_id: WorkspaceId,
) -> bool {
    let project_ids = list_workspace_projects(state, workspace_id);
    let task_ids = list_workspace_tasks(state, workspace_id, &project_ids);
    has_unfinished_run(state, &task_ids)
}

pub fn remove_work_of_deleted_workspace(
    state: &mut StoredState,
    workspace_id: WorkspaceId,
) {
    let project_ids = list_workspace_projects(state, workspace_id);
    let task_ids = list_workspace_tasks(state, workspace_id, &project_ids);
    remove_tasks_with_runs(state, &task_ids);
    remove_projects_with_work(state, &project_ids);
    forget_workspace_in_scopes(state, workspace_id);
    remove_library_seen_in_no_workspace(state);
    remove_workflows_seen_in_no_workspace(state);
    append_notification(state, ChangeTopic::Projects);
    append_notification(state, ChangeTopic::Workflows);
    announce_removed_work(state);
}

fn list_workspace_projects(
    state: &StoredState,
    workspace_id: WorkspaceId,
) -> BTreeSet<ProjectId> {
    state
        .projects
        .values()
        .filter(|project| project.workspace_id == workspace_id)
        .map(|project| project.id)
        .collect()
}

fn list_workspace_tasks(
    state: &StoredState,
    workspace_id: WorkspaceId,
    project_ids: &BTreeSet<ProjectId>,
) -> BTreeSet<TaskId> {
    let mut task_ids = list_project_tasks(state, project_ids);
    let workspace_place = TaskPlace::InWorkspace { workspace_id };
    for task in state.tasks.values() {
        if task.place == workspace_place {
            task_ids.insert(task.id);
        }
    }
    task_ids
}
