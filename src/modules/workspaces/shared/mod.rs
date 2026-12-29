#[cfg(feature = "server")]
mod memberships;
mod sealed_workspace_key;
mod workspace;
#[cfg(feature = "server")]
mod workspace_book;
#[cfg(feature = "server")]
mod workspace_state;

#[cfg(feature = "server")]
pub use memberships::{
    find_member_workspace_mut, is_workspace_member, list_used_workspaces,
    name_member, name_workspace, require_device_access,
    require_every_workspace, require_whole_account, require_workspace_member,
};
pub use sealed_workspace_key::SealedWorkspaceKey;
pub use workspace::Workspace;
#[cfg(feature = "server")]
pub use workspace_book::WorkspaceBook;
#[cfg(feature = "server")]
pub use workspace_state::{
    Member, WorkspaceNeighbours, WorkspaceServer, WorkspaceState,
};
