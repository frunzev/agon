mod features;
mod shared;

pub use crate::features::choose_devices::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, WORKSPACE_DEVICE,
    WORKSPACE_DEVICES, WORKSPACE_KEY,
};
#[cfg(feature = "server")]
pub use crate::features::choose_devices::{
    ask_for_new_keys, current_key_generation, grant_workspace,
    refuse_last_client, refuse_unread_keys, require_current_key,
};
pub use crate::features::create_workspace::{
    CreateWorkspaceRequest, RenameWorkspaceRequest, WORKSPACE, WORKSPACE_NAME,
    WORKSPACES,
};
pub use crate::shared::{SealedWorkspaceKey, Workspace};
#[cfg(feature = "server")]
pub use crate::shared::{
    Member, WorkspaceBook, WorkspaceNeighbours, WorkspaceServer,
    WorkspaceState, find_member_workspace_mut, is_workspace_member,
    list_used_workspaces, name_workspace, require_device_access,
    require_every_workspace, require_whole_account, require_workspace_member,
};
#[cfg(feature = "server")]
use std::sync::Arc;

#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "server")]
pub fn answer_workspace_requests<Server: WorkspaceServer>()
-> Router<Arc<Server>> {
    features::create_workspace::answer_requests()
        .merge(features::choose_devices::answer_requests())
}
