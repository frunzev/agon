#[cfg(feature = "device")]
mod device;
mod sealed_workspace_key;
#[cfg(feature = "server")]
mod server;
mod workspace;

#[cfg(feature = "device")]
pub use device::{
    AccountDevices, AccountServer, AccountUpdates, AccountWorkspaces,
    CHANGED_MEANWHILE_STATUS, DeviceProblem, KeyHandover, KeyRecipient,
    KeySafe, KeyTrust, OwnKeys, RequestMethod, ServerRequest, TrustedSenders,
    UnreadableSealedText, WorkspaceDevice, WorkspaceKeyProblem,
    WorkspaceKeyring, WorkspaceSession, ask_for, hand_over_key,
    hand_over_new_key, has_outdated_key, is_proven_member,
    keep_proven_workspaces, list_current_keys, list_proven_devices,
    name_member_path, name_workspace_path, open_key_chain, prove_approvals,
    prove_devices, prove_protection, verify_key_handover,
};
pub use sealed_workspace_key::SealedWorkspaceKey;
#[cfg(feature = "server")]
pub use server::{
    AccessMarks, HandedKey, Member, ReturnedAccess, WorkspaceAnswers,
    WorkspaceBook, WorkspaceServer, WorkspaceState, change_approval_policy,
    change_protected_files, find_member_workspace_mut, is_workspace_member,
    list_used_workspaces, name_member, name_workspace, require_device_access,
    require_every_workspace, require_whole_account, require_workspace_member,
};
pub use workspace::{
    Workspace, WorkspaceApprovals, WorkspaceProofs, WorkspaceProtection,
    sign_first_settings,
};
