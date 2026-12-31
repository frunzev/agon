use std::iter::successors;

use agon_shared::answering::ServerError;
use agon_shared::ids::DeviceId;

use crate::devices::shared::StoredState;
use crate::workspaces::require_device_access;

const OPENS_LESS: &str = concat!(
    "this device is not in every workspace of that device, ",
    "so it can only take it out of the workspaces they share",
);

pub fn require_revoking_right(
    state: &StoredState,
    revoker_id: &DeviceId,
    target_id: &DeviceId,
) -> Result<(), ServerError> {
    let keeps_server = state
        .server_group
        .find_member_of_device(revoker_id)
        .is_some();
    if keeps_server || was_let_in_through(state, target_id, revoker_id) {
        return Ok(());
    }
    require_device_access(state, revoker_id, target_id)
        .map_err(|_| ServerError::Forbidden(OPENS_LESS))
}

fn was_let_in_through(
    state: &StoredState,
    device_id: &DeviceId,
    approver_id: &DeviceId,
) -> bool {
    let find_approver = |device_id: &&DeviceId| {
        state.devices.get(*device_id)?.approved_by.as_ref()
    };
    successors(find_approver(&device_id), find_approver)
        .take(state.devices.len())
        .any(|approver| approver == approver_id)
}
