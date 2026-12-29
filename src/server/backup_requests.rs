use agon_modules::workspaces::{require_device_access, require_whole_account};
use agon_shared::answering::ServerError;
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::DeviceId;
use agon_shared::refusals::Refusal;
use orchestration_core::device::DeviceKind;
use orchestration_core::server_group::ServerGroup;

use crate::device_registration::name_device;
use crate::server_group_changes::{
    drop_member, refuse_active_host, trusted_client,
};
use crate::stored_state::StoredState;

pub fn refuse_server_keeper(
    state: &StoredState,
    device_id: &DeviceId,
) -> Result<(), Refusal> {
    refuse_active_host(state, device_id)?;
    let is_asked = state.requested_backups.contains(device_id);
    let member = state.server_group.find_member_of_device(device_id);
    if is_asked || member.is_some() {
        return Err(Refusal::Conflict(
            "this device keeps a backup of the app server; stop the backup \
             first"
                .to_owned(),
        ));
    }
    Ok(())
}

pub fn request_backup(
    state: &mut StoredState,
    caller_id: &DeviceId,
    device_id: &DeviceId,
) -> Result<Change<ServerGroup>, ServerError> {
    if state.server_group.term.is_none() {
        return Err(ServerError::Conflict(
            "the app server keeps no backups".to_owned(),
        ));
    }
    let device = trusted_client(state, device_id)?;
    if device.kind != DeviceKind::Computer {
        return Err(ServerError::Forbidden(
            "only a computer can keep a backup of the app server",
        ));
    }
    require_device_access(state, caller_id, device_id)?;
    let event_text =
        format!("Asked {} to keep a backup of the app server", device.name);

    let group = state.server_group.clone();
    let is_member = group.find_member_of_device(device_id).is_some();
    if is_member || state.requested_backups.contains(device_id) {
        return Ok(Change::unchanged(group));
    }
    if require_whole_account(state, device_id).is_err() {
        return Err(ServerError::Forbidden(
            "a backup holds every workspace; add this device to all of them \
             first",
        ));
    }
    state.requested_backups.insert(device_id.clone());
    Ok(Change::recorded(
        group,
        ChangeTopic::ServerGroup,
        event_text,
    ))
}

pub fn withdraw_backup(
    state: &mut StoredState,
    caller_id: &DeviceId,
    device_id: &DeviceId,
) -> Result<Change<ServerGroup>, ServerError> {
    let device = state
        .devices
        .get(device_id)
        .ok_or(ServerError::NotFound("the device"))?;
    require_device_access(state, caller_id, device_id)?;
    let was_only_requested = state.requested_backups.remove(device_id);
    if !was_only_requested {
        return drop_member(state, device_id);
    }

    let device_name = name_device(state, device_id);
    let event_text =
        format!("{device_name} will not keep a backup of the app server");
    Ok(Change::recorded(
        state.server_group.clone(),
        ChangeTopic::ServerGroup,
        event_text,
    ))
}
