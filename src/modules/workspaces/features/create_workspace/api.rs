#[cfg(feature = "server")]
mod rules;
#[cfg(feature = "server")]
mod server;

use serde::{Deserialize, Serialize};

use crate::shared::SealedWorkspaceKey;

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
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenameWorkspaceRequest {
    pub name: String,
}
