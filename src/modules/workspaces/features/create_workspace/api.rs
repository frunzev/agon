mod requests;
#[cfg(feature = "server")]
mod server;

pub use requests::{
    CreateWorkspaceRequest, RenameWorkspaceRequest, WORKSPACE, WORKSPACE_NAME,
    WORKSPACES,
};
#[cfg(feature = "server")]
pub use server::answer_requests;
