use agon_modules::devices::sign_server_term;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use super::removed_server_steps::{read_term, wait_for_servers};
use crate::support::error_description::describe;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;

fn leave_out_the_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let leading_name = captured(captures, 0)?;
    let left_out_name = captured(captures, 1)?;
    let misled_name = captured(captures, 2)?;
    let leading_id = world.machine(&leading_name)?.read_device_id()?;
    let left_out_id = world.machine(&left_out_name)?.read_device_id()?;
    wait_for_servers(world, &misled_name, &[&leading_id, &left_out_id])?;
    world.machine_mut(&left_out_name)?.stop();

    let leading = world.machine_mut(&leading_name)?;
    leading.stop();
    let mut server_data = leading.read_server_data()?;
    let own_term = read_term(&server_data)?;
    let next_term = sign_server_term(
        &leading.read_identity()?,
        own_term.number + 1,
        own_term.server_id,
    );
    let group = &mut server_data["server_group"];
    group["term"] = serde_json::to_value(next_term).map_err(describe)?;
    let members = group["members"]
        .as_array_mut()
        .ok_or("the app server lists no members")?;
    members.retain(|member| {
        member["membership"]["device_id"] == leading_id.as_str()
    });
    leading.write_server_data(&server_data)?;
    leading.start_again()?;
    wait_for_servers(world, &misled_name, &[&leading_id])
}

fn revoke_on_the_left_out_backup(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let misled_name = captured(captures, 0)?;
    let leading_name = captured(captures, 1)?;
    let left_out_name = captured(captures, 2)?;
    let leading_id = world.machine(&leading_name)?.read_device_id()?;
    world.machine_mut(&misled_name)?.stop();
    world.machine_mut(&leading_name)?.stop();
    world.machine_mut(&left_out_name)?.start_again()?;
    world.move_host_to(&left_out_name)?;
    world.host()?.run(&json!({
        "command": "revoke_device",
        "device_id": leading_id,
    }))?;
    Ok(())
}

pub const LEFT_OUT_BACKUP_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} no longer names {string} to {string}",
        handler: leave_out_the_backup,
    },
    StepDefinition {
        pattern: "{string} is off while the user revokes {string} on \
                  {string}",
        handler: revoke_on_the_left_out_backup,
    },
];
