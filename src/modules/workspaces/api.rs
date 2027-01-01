mod features;
mod shared;

#[cfg(feature = "server")]
use std::sync::Arc;

#[cfg(feature = "server")]
use axum::Router;

pub use crate::workspaces::features::choose_devices::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, WORKSPACE_DEVICE,
};
#[cfg(feature = "device")]
pub use crate::workspaces::features::choose_devices::{
    CHOOSE_DEVICES_COMMAND_NAMES, ChooseDevicesCommand,
    accept_workspaces_of_proven_device, answer_choose_devices_command,
    answer_key_requests, ask_with_current_keys, catch_up_server,
    renew_own_workspace_keys, replace_every_key_without,
};
#[cfg(feature = "server")]
pub use crate::workspaces::features::choose_devices::{
    MOST_KEY_CHANGES_A_DAY, ask_for_new_keys, collect_returned_access,
    grant_to_joined_device, has_two_new_keys, refuse_last_client,
    refuse_unread_keys, require_read_keys, take_returned_access,
    take_returned_workspace,
};
#[cfg(feature = "server")]
pub use crate::workspaces::features::create_workspace::open_first_workspace;
#[cfg(feature = "device")]
pub use crate::workspaces::features::create_workspace::{
    CREATE_WORKSPACE_COMMAND_NAMES, CreateWorkspaceCommand, ProjectPlaces,
    SharedSkills, answer_create_workspace_command, list_workspaces,
};
pub use crate::workspaces::features::create_workspace::{
    CreateWorkspaceRequest, RenameWorkspaceRequest, WORKSPACES,
};
#[cfg(feature = "server")]
pub use crate::workspaces::shared::{
    AccessMarks, HandedKey, Member, ReturnedAccess, WorkspaceAnswers,
    WorkspaceBook, WorkspaceServer, WorkspaceState, change_approval_policy,
    change_protected_files, is_workspace_member, list_used_workspaces,
    require_device_access, require_every_workspace, require_whole_account,
    require_workspace_member,
};
#[cfg(feature = "device")]
pub use crate::workspaces::shared::{
    AccountDevices, AccountServer, AccountUpdates, AccountWorkspaces,
    DeviceProblem, KeyRecipient, KeySafe, KeyTrust, OwnKeys, RequestMethod,
    ServerRequest, TrustedSenders, UnreadableSealedText, WorkspaceDevice,
    WorkspaceKeyProblem, WorkspaceKeyring, hand_over_key, hand_over_new_key,
    has_outdated_key, keep_proven_workspaces, list_current_keys,
    prove_approvals, prove_protection,
};
pub use crate::workspaces::shared::{
    SealedWorkspaceKey, Workspace, WorkspaceApprovals, WorkspaceProofs,
    WorkspaceProtection, sign_first_settings,
};

#[cfg(feature = "server")]
pub fn answer_requests<Server: WorkspaceServer>() -> Router<Arc<Server>> {
    features::create_workspace::answer_requests()
        .merge(features::choose_devices::answer_requests())
}
