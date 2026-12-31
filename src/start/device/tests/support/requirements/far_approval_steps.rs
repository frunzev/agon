use agon_modules::devices::{
    ChangeDeviceRoleRequest, DEVICE_ROLE, GrantedDevice, sign_device_grant,
};
use agon_shared::clock::Clock;
use agon_shared::ids::DeviceId;
use chrono::TimeDelta;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::signed_calls::{
    CHANGING_METHOD, send_call, sign_call_with_body,
};

const DEVICE_PLACE: &str = "{device_id}";

fn approve_with_far_date(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let machine_name = captured(captures, 1)?;
    let days_ahead = captures.numbers.first().ok_or("no days captured")?;
    let days_ahead = i64::try_from(*days_ahead).map_err(describe)?;
    let approver = world.identity_of(&client_name)?;
    let now = world.server_clock.now();
    let fleet = world.fleet()?;
    let device_id = DeviceId(fleet.runner(&machine_name)?.device_id.clone());
    let stored_state = fleet.server.read_stored_state()?;
    let device = stored_state
        .devices
        .get(&device_id)
        .ok_or("the app server does not know the device")?;

    let far_date = now + TimeDelta::days(days_ahead);
    let granted_device = GrantedDevice::from(device);
    let request = ChangeDeviceRoleRequest {
        role: device.role,
        grant: sign_device_grant(&approver, &granted_device, far_date),
    };
    let body = serde_json::to_string(&request).map_err(describe)?;
    let path = DEVICE_ROLE.replace(DEVICE_PLACE, &device_id.0);
    let call =
        sign_call_with_body(&approver, CHANGING_METHOD, &path, body, now)?;
    let answer = send_call(&fleet.server.address, &call)?;
    world.last_answer = Some(answer);
    Ok(())
}

pub const FAR_APPROVAL_STEPS: &[StepDefinition<CommunicationWorld>] =
    &[StepDefinition {
        pattern: "{string} approves {string} again with a date {int} days \
                  ahead",
        handler: approve_with_far_date,
    }];
