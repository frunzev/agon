use orchestration_core::identifiers::{
    DeviceId, RuleId, SkillId, WorkflowId, WorkspaceId,
};
use orchestration_core::library::Skill;
use orchestration_core::scope::{ProjectScope, Scope, WorkspaceScope};
use orchestration_core::scope_rules::workspace_scope_includes;

use crate::error::ServerError;
use crate::memberships::{is_workspace_member, require_every_workspace};
use crate::stored_state::StoredState;

const FOREIGN_ITEM: ServerError =
    ServerError::Forbidden("the device is in no workspace this is for");

pub fn reaches_workspaces(
    state: &StoredState,
    device_id: &DeviceId,
    workspace_scope: &WorkspaceScope,
) -> bool {
    match workspace_scope {
        WorkspaceScope::AllWorkspaces => true,
        WorkspaceScope::OnlyWorkspaces { workspaces } => {
            workspaces.iter().any(|workspace_id| {
                is_workspace_member(state, device_id, *workspace_id)
            })
        }
    }
}

pub fn reaches_scope(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> bool {
    if scope.projects == ProjectScope::AllProjects {
        return reaches_workspaces(state, device_id, &scope.workspaces);
    }
    list_covered_workspaces(state, scope)
        .into_iter()
        .any(|workspace_id| {
            is_workspace_member(state, device_id, workspace_id)
        })
}

pub fn require_whole_scope_access(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> Result<(), ServerError> {
    let workspace_ids = list_covered_workspaces(state, scope);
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
    require_whole_scope_access(state, device_id, &skill.scope)
}

pub fn require_rule_change(
    state: &StoredState,
    device_id: &DeviceId,
    rule_id: RuleId,
) -> Result<(), ServerError> {
    let rule = state.rules.get(&rule_id);
    let rule = rule.ok_or(ServerError::NotFound("the rule"))?;
    require_whole_scope_access(state, device_id, &rule.scope)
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

pub fn require_scope_deletion(
    state: &StoredState,
    device_id: &DeviceId,
    scope: &Scope,
) -> Result<(), ServerError> {
    let is_orphan = list_covered_workspaces(state, scope).is_empty();
    if is_orphan {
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
) -> Vec<WorkspaceId> {
    let workspace_ids: Vec<WorkspaceId> = match &scope.projects {
        ProjectScope::AllProjects => {
            state.workspaces.keys().copied().collect()
        }
        ProjectScope::OnlyProjects { projects } => projects
            .iter()
            .filter_map(|project_id| state.projects.get(project_id))
            .map(|project| project.workspace_id)
            .collect(),
    };
    workspace_ids
        .into_iter()
        .filter(|workspace_id| {
            workspace_scope_includes(&scope.workspaces, *workspace_id)
        })
        .collect()
}
