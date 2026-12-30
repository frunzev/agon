use std::collections::{BTreeMap, BTreeSet};

use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};

use crate::projects::shared::Project;

#[must_use]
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
