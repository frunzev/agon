#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod returned_values;
#[cfg(feature = "server")]
mod rules;
#[cfg(feature = "server")]
mod server;

use agon_shared::ids::DeviceId;
use serde::{Deserialize, Serialize};

use crate::workspaces::shared::SealedWorkspaceKey;

#[cfg(feature = "device")]
pub use device::{
    CHOOSE_DEVICES_COMMAND_NAMES, ChooseDevicesCommand,
    accept_workspaces_of_proven_device, answer_choose_devices_command,
    answer_key_requests, ask_with_current_keys, catch_up_server,
    renew_own_workspace_keys, replace_every_key_without,
};
#[cfg(feature = "server")]
pub use returned_values::{AccessMarks, HandedKey, ReturnedAccess};
#[cfg(feature = "server")]
pub use rules::{
    MOST_KEY_CHANGES_A_DAY, ask_for_new_keys, collect_returned_access,
    grant_to_joined_device, has_two_new_keys, refuse_last_client,
    take_returned_access, take_returned_workspace,
};
#[cfg(feature = "server")]
pub use server::{answer_requests, refuse_unread_keys, require_read_keys};

pub const WORKSPACE_DEVICES: &str = "/workspaces/{workspace_id}/devices";
pub const WORKSPACE_DEVICE: &str =
    "/workspaces/{workspace_id}/devices/{device_id}";
pub const WORKSPACE_KEY: &str = "/workspaces/{workspace_id}/key";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddWorkspaceDeviceRequest {
    pub device_id: DeviceId,
    pub sealed_workspace_key: SealedWorkspaceKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeWorkspaceKeyRequest {
    pub expected_generation: u64,
    pub new_keys: Vec<AddWorkspaceDeviceRequest>,
    pub left_out: Vec<DeviceId>,
}
