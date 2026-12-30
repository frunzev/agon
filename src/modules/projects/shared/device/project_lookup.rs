use agon_shared::ids::ProjectId;

use crate::devices::NodeError;
use crate::projects::shared::Project;

pub fn find_project(
    projects: &[Project],
    project_id: ProjectId,
) -> Result<&Project, NodeError> {
    projects
        .iter()
        .find(|project| project.id == project_id)
        .ok_or_else(|| NodeError::NotFound {
            kind: "project",
            identifier: project_id.0.to_string(),
        })
}
