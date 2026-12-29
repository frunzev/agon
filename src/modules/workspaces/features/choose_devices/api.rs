mod requests;
#[cfg(feature = "server")]
mod server;

pub use requests::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, WORKSPACE_DEVICE,
    WORKSPACE_DEVICES, WORKSPACE_KEY,
};
#[cfg(feature = "server")]
pub use server::{
    answer_requests, ask_for_new_keys, current_key_generation,
    grant_workspace, refuse_last_client, refuse_unread_keys,
    require_current_key,
};
