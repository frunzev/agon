use orchestration_core::identifiers::{ProjectId, WorkspaceId};
use orchestration_core::scope_rules::workspace_scope_includes;
use orchestration_core::task::{Task, TaskPlace};
use orchestration_core::workflow::Workflow;
use orchestration_core::workspace::Project;

use crate::error::ServerError;
use crate::stored_state::StoredState;

const WORKFLOW_OF_OTHER_WORKSPACES: &str =
    "this workflow is not available in this workspace";

pub fn find_task_workspace(
    state: &StoredState,
    task: &Task,
) -> Result<WorkspaceId, ServerError> {
    match task.place {
        TaskPlace::InProject { project_id } => {
            let project = find_project(state, project_id)?;
            Ok(project.workspace_id)
        }
        TaskPlace::InWorkspace { workspace_id } => {
            if !state.workspaces.contains_key(&workspace_id) {
                return Err(ServerError::NotFound("the workspace"));
            }
            Ok(workspace_id)
        }
    }
}

pub fn find_task_project<'state>(
    state: &'state StoredState,
    task: &Task,
) -> Result<Option<&'state Project>, ServerError> {
    match task.place {
        TaskPlace::InProject { project_id } => {
            Ok(Some(find_project(state, project_id)?))
        }
        TaskPlace::InWorkspace { .. } => Ok(None),
    }
}

pub fn require_workflow_in_task_workspace(
    state: &StoredState,
    task: &Task,
    workflow: &Workflow,
) -> Result<(), ServerError> {
    let workspace_id = find_task_workspace(state, task)?;
    if workspace_scope_includes(&workflow.availability, workspace_id) {
        return Ok(());
    }
    Err(ServerError::Invalid(
        WORKFLOW_OF_OTHER_WORKSPACES.to_owned(),
    ))
}

fn find_project(
    state: &StoredState,
    project_id: ProjectId,
) -> Result<&Project, ServerError> {
    state
        .projects
        .get(&project_id)
        .ok_or(ServerError::NotFound("the project"))
}
