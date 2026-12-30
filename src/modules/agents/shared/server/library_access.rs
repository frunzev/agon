use std::collections::BTreeSet;

use agon_shared::answering::ServerError;
use agon_shared::ids::{DeviceId, WorkflowId, WorkspaceId};
use agon_shared::scope::{
    ProjectScope, Scope, WorkspaceScope, workspace_scope_includes,
};

use crate::devices::StoredState;
use crate::projects::list_project_places;
use crate::workspaces::{
    is_workspace_member, list_used_workspaces, require_every_workspace,
};

pub const FOREIGN_ITEM: ServerError =
    ServerError::Forbidden("the device is in no workspace this is for");

#[must_use]
pub fn reaches_workspaces(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_scope: &WorkspaceScope,
) -> bool {
    state.workspace_book.list().any(|workspace| {
        workspace_scope_includes(workspace_scope, workspace.id)
            && is_workspace_member(state, device_id, workspace.id)
    })
}

pub fn reaches_scope(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> bool {
    let workspace_ids = list_covered_workspaces(state, scope);
    if workspace_ids.is_empty() {
        let named = &scope.workspaces;
        return require_whole_availability(state, device_id, named).is_ok();
    }
    workspace_ids.into_iter().any(|workspace_id| {
        is_workspace_member(state, device_id, workspace_id)
    })
}

fn require_whole_scope_access(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> Result<(), ServerError> {
    let covered_ids = list_covered_workspaces(state, scope);
    let mut workspace_ids = list_used_workspaces(state);
    workspace_ids.retain(|workspace_id| covered_ids.contains(workspace_id));
    if workspace_ids.is_empty() {
        return Err(FOREIGN_ITEM);
    }
    Ok(require_every_workspace(state, device_id, &workspace_ids)?)
}

pub fn require_whole_availability(
    state: &StoredState,
    device_id: &DeviceId,
    availability: &WorkspaceScope,
) -> Result<(), ServerError> {
    let scope = Scope {
        workspaces: availability.clone(),
        projects: ProjectScope::AllProjects,
    };
    require_whole_scope_access(state, device_id, &scope)
}

pub fn require_scope_saving(
    state: &StoredState,
    device_id: &DeviceId,
    stored_scope: Option<&Scope>,
    new_scope: &Scope,
) -> Result<(), ServerError> {
    if let Some(stored_scope) = stored_scope {
        require_stored_scope_access(state, device_id, stored_scope)?;
    }
    if stored_scope == Some(new_scope) {
        return Ok(());
    }
    require_whole_scope_access(state, device_id, new_scope)
}

pub fn require_workflow_change(
    state: &StoredState,
    device_id: &DeviceId,
    workflow_id: WorkflowId,
) -> Result<(), ServerError> {
    let record = state.workflows.get(&workflow_id);
    let record = record.ok_or(ServerError::NotFound("the workflow"))?;
    let availability = &record.current.availability;
    require_whole_availability(state, device_id, availability)
}

pub fn require_stored_scope_access(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> Result<(), ServerError> {
    let counts_nowhere = list_covered_workspaces(state, scope).is_empty();
    if counts_nowhere {
        return require_whole_availability(
            state,
            device_id,
            &scope.workspaces,
        );
    }
    require_whole_scope_access(state, device_id, scope)
}

fn list_covered_workspaces(
    state: &StoredState,
    scope: &Scope,
) -> BTreeSet<WorkspaceId> {
    let named = &scope.workspaces;
    match &scope.projects {
        ProjectScope::AllProjects => state
            .workspace_book
            .list()
            .map(|workspace| workspace.id)
            .filter(|workspace_id| {
                workspace_scope_includes(named, *workspace_id)
            })
            .collect(),
        ProjectScope::OnlyProjects { projects } => {
            list_project_places(&state.projects, named, projects)
        }
    }
}
