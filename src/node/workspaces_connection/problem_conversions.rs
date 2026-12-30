use agon_modules::workspaces::DeviceProblem;
use agon_shared::ids::WorkspaceId;

use crate::node_error::NodeError;

impl From<NodeError> for DeviceProblem {
    fn from(problem: NodeError) -> Self {
        match problem {
            NodeError::ServerRejected { status, message } => {
                Self::ServerRejected { status, message }
            }
            NodeError::WorkspaceKey(problem) => Self::WorkspaceKey(problem),
            NodeError::MissingWorkspaceKey(workspace_id) => {
                Self::MissingWorkspaceKey(WorkspaceId(workspace_id))
            }
            problem => Self::Elsewhere(Box::new(problem)),
        }
    }
}

impl From<DeviceProblem> for NodeError {
    fn from(problem: DeviceProblem) -> Self {
        match problem {
            DeviceProblem::Security(problem) => Self::Security(problem),
            DeviceProblem::Name(problem) => Self::Name(problem),
            DeviceProblem::WorkspaceKey(problem) => {
                Self::WorkspaceKey(problem)
            }
            DeviceProblem::MissingWorkspaceKey(workspace_id) => {
                Self::MissingWorkspaceKey(workspace_id.0)
            }
            DeviceProblem::NotFound { kind, identifier } => {
                Self::NotFound { kind, identifier }
            }
            DeviceProblem::ServerRejected { status, message } => {
                Self::ServerRejected { status, message }
            }
            DeviceProblem::UnreadableAnswer(problem) => {
                Self::UnreadableAnswer(problem)
            }
            DeviceProblem::Json(problem) => Self::Json(problem),
            DeviceProblem::InvalidRouteValue(value) => {
                Self::InvalidRouteValue(value)
            }
            DeviceProblem::Elsewhere(problem) => problem
                .downcast::<Self>()
                .map_or_else(Self::Elsewhere, |known| *known),
        }
    }
}
