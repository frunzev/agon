use std::collections::{BTreeMap, BTreeSet};

use orchestration_core::identifiers::{ProjectId, WorkspaceId};
use orchestration_core::scope::WorkspaceScope;
use orchestration_core::scope_rules::workspace_scope_includes;
use orchestration_core::workspace::Project;

pub fn list_project_places(
    projects: &BTreeMap<ProjectId, Project>,
    workspace_scope: &WorkspaceScope,
    project_ids: &[ProjectId],
) -> BTreeSet<WorkspaceId> {
    project_ids
        .iter()
        .filter_map(|project_id| projects.get(project_id))
        .map(|project| project.workspace_id)
        .filter(|workspace_id| {
            workspace_scope_includes(workspace_scope, *workspace_id)
        })
        .collect()
}
