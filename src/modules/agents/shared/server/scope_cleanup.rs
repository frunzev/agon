use std::collections::{BTreeMap, BTreeSet};

use agon_shared::encryption::SignedItem;
use agon_shared::ids::{ProjectId, SkillId, WorkspaceId};
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};

use crate::devices::StoredState;
use crate::projects::{Project, list_project_places};

pub fn forget_projects_in_scopes(
    state: &mut StoredState,
    project_ids: &BTreeSet<ProjectId>,
) {
    let projects = &state.projects;
    for skill in list_unsigned(state.skills.values_mut()) {
        skill.scope = without_projects(&skill.scope, project_ids, projects);
    }
    for rule in list_unsigned(state.rules.values_mut()) {
        rule.scope = without_projects(&rule.scope, project_ids, projects);
    }
}

pub fn forget_workspace_in_scopes(
    state: &mut StoredState,
    workspace_id: WorkspaceId,
) {
    for skill in list_unsigned(state.skills.values_mut()) {
        skill.scope = without_workspace(&skill.scope, workspace_id);
    }
    for rule in list_unsigned(state.rules.values_mut()) {
        rule.scope = without_workspace(&rule.scope, workspace_id);
    }
}

pub fn remove_library_seen_in_no_workspace(state: &mut StoredState) {
    let unseen_skill_ids: BTreeSet<SkillId> = state
        .skills
        .values()
        .filter(|skill| {
            is_seen_in_no_workspace(state, &skill.scope.workspaces)
        })
        .map(|skill| skill.id)
        .collect();
    let unseen_rule_ids: BTreeSet<_> = state
        .rules
        .values()
        .filter(|rule| is_seen_in_no_workspace(state, &rule.scope.workspaces))
        .map(|rule| rule.id)
        .collect();

    state
        .skills
        .retain(|skill_id, _| !unseen_skill_ids.contains(skill_id));
    state
        .rules
        .retain(|rule_id, _| !unseen_rule_ids.contains(rule_id));
    forget_skills_in_tasks(state, &unseen_skill_ids);
}

pub fn forget_skills_in_tasks(
    state: &mut StoredState,
    skill_ids: &BTreeSet<SkillId>,
) {
    for task in list_unsigned(state.tasks.values_mut()) {
        task.skills.retain(|skill_id| !skill_ids.contains(skill_id));
    }
}

fn list_unsigned<'items, Item: SignedItem + 'items>(
    items: impl Iterator<Item = &'items mut Item>,
) -> impl Iterator<Item = &'items mut Item> {
    items.filter(|item| item.proof().is_none())
}

#[must_use]
pub fn is_seen_in_no_workspace(
    state: &StoredState,
    workspace_scope: &WorkspaceScope,
) -> bool {
    match workspace_scope {
        WorkspaceScope::AllWorkspaces => false,
        WorkspaceScope::OnlyWorkspaces { workspaces } => {
            let has_known_workspace = workspaces.iter().any(|workspace_id| {
                state.workspace_book.contains(*workspace_id)
            });
            !has_known_workspace
        }
    }
}

fn without_projects(
    scope: &Scope,
    removed_ids: &BTreeSet<ProjectId>,
    projects: &BTreeMap<ProjectId, Project>,
) -> Scope {
    let ProjectScope::OnlyProjects {
        projects: named_ids,
    } = &scope.projects
    else {
        return scope.clone();
    };
    let mut kept_ids = named_ids.clone();
    kept_ids.retain(|project_id| !removed_ids.contains(project_id));

    let named = &scope.workspaces;
    let earlier_places = list_project_places(projects, named, named_ids);
    let kept_places = list_project_places(projects, named, &kept_ids);
    let loses_last_place =
        kept_places.is_empty() && !earlier_places.is_empty();
    let workspaces = if loses_last_place {
        WorkspaceScope::OnlyWorkspaces {
            workspaces: earlier_places.into_iter().collect(),
        }
    } else {
        named.clone()
    };
    Scope {
        workspaces,
        projects: ProjectScope::OnlyProjects { projects: kept_ids },
    }
}

fn without_workspace(scope: &Scope, workspace_id: WorkspaceId) -> Scope {
    let workspaces = match &scope.workspaces {
        WorkspaceScope::AllWorkspaces => WorkspaceScope::AllWorkspaces,
        WorkspaceScope::OnlyWorkspaces { workspaces } => {
            let kept_workspaces = workspaces
                .iter()
                .filter(|listed_id| **listed_id != workspace_id)
                .copied()
                .collect();
            WorkspaceScope::OnlyWorkspaces {
                workspaces: kept_workspaces,
            }
        }
    };
    Scope {
        workspaces,
        projects: scope.projects.clone(),
    }
}
