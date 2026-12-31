#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod rules;
#[cfg(feature = "server")]
mod server;

use serde::{Deserialize, Serialize};

use crate::workspaces::shared::{SealedWorkspaceKey, WorkspaceProofs};

#[cfg(feature = "device")]
pub use device::{
    CREATE_WORKSPACE_COMMAND_NAMES, CreateWorkspaceCommand, ProjectPlaces,
    SharedSkills, answer_create_workspace_command, list_workspaces,
};
#[cfg(feature = "server")]
pub use rules::open_first_workspace;
#[cfg(feature = "server")]
pub use server::answer_requests;

pub const WORKSPACES: &str = "/workspaces";
pub const WORKSPACE: &str = "/workspaces/{workspace_id}";
pub const WORKSPACE_NAME: &str = "/workspaces/{workspace_id}/name";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(bound(deserialize = "Skills: Default + Deserialize<'de>"))]
pub struct CreateWorkspaceRequest<Skills> {
    pub name: String,
    pub sealed_workspace_key: SealedWorkspaceKey,
    #[serde(default)]
    pub shared_skills: Skills,
    #[serde(default)]
    pub proofs: WorkspaceProofs,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameWorkspaceRequest {
    pub name: String,
}
