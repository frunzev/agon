use std::collections::BTreeSet;

use orchestration_core::identifiers::{
    DeviceId, RuleId, SkillId, WorkflowId, WorkspaceId,
};
use orchestration_core::library::Skill;
use orchestration_core::scope::{ProjectScope, Scope, WorkspaceScope};
use orchestration_core::scope_rules::workspace_scope_includes;

use crate::error::ServerError;
use crate::memberships::{
    is_workspace_member, list_used_workspaces, require_every_workspace,
};
use crate::project_places::list_project_places;
use crate::stored_state::StoredState;

const FOREIGN_ITEM: ServerError =
    ServerError::Forbidden("the device is in no workspace this is for");

pub fn reaches_workspaces(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_scope: &WorkspaceScope,
) -> bool {
    state.workspaces.keys().any(|workspace_id| {
        workspace_scope_includes(workspace_scope, *workspace_id)
            && is_workspace_member(state, device_id, *workspace_id)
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
    require_every_workspace(state, device_id, &workspace_ids)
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

pub fn require_skill_access(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
) -> Result<(), ServerError> {
    let skill = find_skill(state, skill_id)?;
    if reaches_scope(state, device_id, &skill.scope) {
        return Ok(());
    }
    Err(FOREIGN_ITEM)
}

pub fn require_skill_change(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
) -> Result<(), ServerError> {
    let skill = find_skill(state, skill_id)?;
    require_stored_scope_access(state, device_id, &skill.scope)
}

pub fn require_rule_change(
    state: &StoredState,
    device_id: &DeviceId,
    rule_id: RuleId,
) -> Result<(), ServerError> {
    let rule = state.rules.get(&rule_id);
    let rule = rule.ok_or(ServerError::NotFound("the rule"))?;
    require_stored_scope_access(state, device_id, &rule.scope)
}

pub fn require_skill_saving(
    state: &StoredState,
    device_id: &DeviceId,
    skill_id: SkillId,
    new_scope: &Scope,
) -> Result<(), ServerError> {
    let stored_skill = state.skills.get(&skill_id);
    let stored_scope = stored_skill.map(|skill| &skill.scope);
    require_scope_saving(state, device_id, stored_scope, new_scope)
}

pub fn require_rule_saving(
    state: &StoredState,
    device_id: &DeviceId,
    rule_id: RuleId,
    new_scope: &Scope,
) -> Result<(), ServerError> {
    let stored_rule = state.rules.get(&rule_id);
    let stored_scope = stored_rule.map(|rule| &rule.scope);
    require_scope_saving(state, device_id, stored_scope, new_scope)
}

fn require_scope_saving(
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

fn require_stored_scope_access(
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

fn find_skill(
    state: &StoredState,
    skill_id: SkillId,
) -> Result<&Skill, ServerError> {
    let skill = state.skills.get(&skill_id);
    skill.ok_or(ServerError::NotFound("the skill"))
}

fn list_covered_workspaces(
    state: &StoredState,
    scope: &Scope,
) -> BTreeSet<WorkspaceId> {
    let named = &scope.workspaces;
    match &scope.projects {
        ProjectScope::AllProjects => state
            .workspaces
            .keys()
            .copied()
            .filter(|workspace_id| {
                workspace_scope_includes(named, *workspace_id)
            })
            .collect(),
        ProjectScope::OnlyProjects { projects } => {
            list_project_places(&state.projects, named, projects)
        }
    }
}
