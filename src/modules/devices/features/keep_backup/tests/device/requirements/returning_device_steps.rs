use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use super::removed_server_steps::{
    read_term, replace_and_revoke, wait_for_servers,
};
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const SAVING_LIMIT: Duration = Duration::from_secs(20);
const COPYING_LIMIT: Duration = Duration::from_secs(90);

fn miss_the_revocation(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let returning_name = captured(captures, 0)?;
    let removed_name = captured(captures, 1)?;
    let next_name = captured(captures, 2)?;
    let removed_id = world.machine(&removed_name)?.read_device_id()?;
    let next_id = world.machine(&next_name)?.read_device_id()?;
    let returning_id = world.machine(&returning_name)?.read_device_id()?;
    let mut server_ids = vec![removed_id.as_str(), next_id.as_str()];
    if world.machine(&returning_name)?.read_server_data().is_ok() {
        server_ids.push(&returning_id);
    }
    wait_for_servers(world, &returning_name, &server_ids)?;

    world.machine_mut(&returning_name)?.stop();
    replace_and_revoke(world, &removed_name, &next_name)
}

fn switch_on_in_turn(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    world.machine_mut(&captured(captures, 0)?)?.start_again()?;
    world.machine_mut(&captured(captures, 1)?)?.start_again()
}

fn check_task_reaches_only_the_new_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let returning_name = captured(captures, 1)?;
    let next = world.machine(&captured(captures, 2)?)?;
    let removed_name = captured(captures, 3)?;

    let task_id = world.save_task_from(&returning_name, &title)?;

    wait_for(SAVING_LIMIT, "the new app server to hold the task", || {
        let held_tasks = &next.read_server_data()?["tasks"];
        Ok((!held_tasks[&task_id].is_null()).then_some(()))
    })?;
    let removed_data = world.machine(&removed_name)?.read_server_data()?;
    if !removed_data["tasks"][&task_id].is_null() {
        return Err(format!("{removed_name} got the task"));
    }
    wait_for_servers(world, &returning_name, &[&next.read_device_id()?])
}

fn check_copies_only_the_new_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let copying = world.machine(&captured(captures, 0)?)?;
    let next = world.machine(&captured(captures, 1)?)?;
    let removed = world.machine(&captured(captures, 2)?)?;
    let next_server_id = read_term(&next.read_server_data()?)?.server_id;
    let removed_id = removed.read_device_id()?;

    wait_for(COPYING_LIMIT, "the copy of the new app server", || {
        let copy = copying.read_server_data()?;
        let is_from_next = read_term(&copy)?.server_id == next_server_id;
        let knows_removal = copy["devices"][&removed_id]["revoked"] == true;
        Ok((is_from_next && knows_removal).then_some(()))
    })
}

pub const RETURNING_DEVICE_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} is off while the user revokes {string} after \
                  {string} took over",
        handler: miss_the_revocation,
    },
    StepDefinition {
        pattern: "{string} and then {string} are switched on again",
        handler: switch_on_in_turn,
    },
    StepDefinition {
        pattern: "the new task {string} from {string} is saved on {string} \
                  and not on {string}",
        handler: check_task_reaches_only_the_new_server,
    },
    StepDefinition {
        pattern: "{string} copies the data of {string} and not of {string}",
        handler: check_copies_only_the_new_server,
    },
];
