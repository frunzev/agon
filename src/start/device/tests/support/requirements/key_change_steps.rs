use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::changing_group::{CLIENT_ROLE, ChangingGroup, Member};
use crate::support::json_text::read_text;
use crate::support::kept_keys::read_state_file;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::test_device::StoppedDevice;

const FIRST_KEY: u64 = 0;

#[derive(Debug)]
pub struct KeyChange {
    pub group: ChangingGroup,
    switched_off: Option<SwitchedOff>,
    other_workspace_id: Option<String>,
    pub refused_with: Option<String>,
}

#[derive(Debug)]
struct SwitchedOff {
    stopped: StoppedDevice,
    device_id: String,
    name: String,
    role: &'static str,
}

pub fn group_of(
    world: &mut SecureWorld,
) -> Result<&mut ChangingGroup, String> {
    Ok(&mut change_of(world)?.group)
}

pub fn change_of(world: &mut SecureWorld) -> Result<&mut KeyChange, String> {
    let key_change = world.key_change.as_mut();
    key_change.ok_or_else(|| "no devices share a workspace".to_owned())
}

fn share_a_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut group = ChangingGroup::start()?;
    group.join_as(&captured(captures, 0)?, CLIENT_ROLE)?;
    group.join_as(&captured(captures, 1)?, CLIENT_ROLE)?;
    group.write_text(&captured(captures, 2)?)?;
    for member in &group.members {
        if group.read_on(member)? != group.written {
            return Err(format!("{} cannot read the task", member.name));
        }
    }
    world.key_change = Some(KeyChange {
        group,
        switched_off: None,
        other_workspace_id: None,
        refused_with: None,
    });
    Ok(())
}

fn revoke_member(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let group = group_of(world)?;
    group.revoke(group.find_member(&captured(captures, 0)?)?)
}

fn leave_by_itself(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let group = group_of(world)?;
    group.leave_by_itself(group.find_member(&captured(captures, 0)?)?)
}

fn wait_for_new_key(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    group_of(world)?.wait_for_new_key()
}

fn write_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    group_of(world)?.write_text(&captured(captures, 0)?)
}

fn switch_off(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let change = change_of(world)?;
    let position = change.group.find_member(&captured(captures, 0)?)?;
    let Member {
        device,
        device_id,
        name,
        role,
    } = change.group.members.remove(position);
    change.switched_off = Some(SwitchedOff {
        stopped: device.stop(),
        device_id,
        name,
        role,
    });
    Ok(())
}

fn switch_on_again(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let change = change_of(world)?;
    let switched_off = change.switched_off.take();
    let returning =
        switched_off
            .filter(|device| device.name == device_name)
            .ok_or_else(|| format!("{device_name} is not switched off"))?;
    change.group.members.push(Member {
        device: returning.stopped.start_again()?,
        device_id: returning.device_id,
        name: returning.name,
        role: returning.role,
    });
    Ok(())
}

fn check_kept_reading(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let (old_task, new_task) =
        (captured(captures, 1)?, captured(captures, 2)?);
    let group = group_of(world)?;
    let mut departed = group.departed.iter();
    let departed = departed
        .find(|departed| departed.name == device_name)
        .ok_or_else(|| format!("{device_name} did not go"))?;
    let readable = group.read_stored(&departed.keyring)?;
    if !readable.contains(&old_task) || readable.contains(&new_task) {
        return Err(format!("{device_name} can read {readable:?}"));
    }
    Ok(())
}

fn check_reading_both(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let group = group_of(world)?;
    let member = &group.members[group.find_member(&device_name)?];
    let readable = group.read_on(member)?;
    for task in [captured(captures, 1)?, captured(captures, 2)?] {
        if !readable.contains(&task) {
            return Err(format!("{device_name} reads only {readable:?}"));
        }
    }
    Ok(())
}

fn use_other_workspace(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let change = change_of(world)?;
    let owner = &change.group.prepared.device;
    let workspace = owner.run(&json!({
        "command": "create_workspace",
        "name": captured(captures, 1)?,
    }))?;
    let workspace_id = read_text(&workspace, "/id")?;
    let member = change.group.find_member(&device_name)?;
    owner.run(&json!({
        "command": "add_device_to_workspace",
        "workspace_id": workspace_id,
        "device_id": change.group.members[member].device_id,
    }))?;
    change.other_workspace_id = Some(workspace_id);
    Ok(())
}

fn take_out_of_other_workspace(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let change = change_of(world)?;
    let member = change.group.find_member(&device_name)?;
    change.group.prepared.device.run(&json!({
        "command": "remove_device_from_workspace",
        "workspace_id": change.other_workspace_id,
        "device_id": change.group.members[member].device_id,
    }))?;
    Ok(())
}

fn check_only_one_new_key(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let workspace_name = captured(captures, 0)?;
    let change = change_of(world)?;
    let changed_id = json!(change.other_workspace_id);
    let server_folder = change.group.prepared.server.data_folder();
    let state = read_state_file(server_folder)?;
    let kept_keys = state["workspace_keys"].as_object();
    let mut changed_count = 0;
    for key in kept_keys
        .into_iter()
        .flat_map(|by_device| by_device.values())
        .filter_map(Value::as_array)
        .flatten()
    {
        let is_changed = key["generation"] != FIRST_KEY;
        if is_changed != (key["workspace_id"] == changed_id) {
            return Err(format!("not only {workspace_name} has a new key"));
        }
        changed_count += usize::from(is_changed);
    }
    if changed_count == 0 {
        return Err(format!("{workspace_name} has no new key"));
    }
    Ok(())
}

pub const KEY_CHANGE_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "{string} and {string} can read the task {string}",
        handler: share_a_task,
    },
    StepDefinition {
        pattern: "the user revokes {string}",
        handler: revoke_member,
    },
    StepDefinition {
        pattern: "{string} leaves its workspace by itself",
        handler: leave_by_itself,
    },
    StepDefinition {
        pattern: "the workspace has a new key a moment later",
        handler: wait_for_new_key,
    },
    StepDefinition {
        pattern: "the user writes the task {string}",
        handler: write_task,
    },
    StepDefinition {
        pattern: "{string} is switched off",
        handler: switch_off,
    },
    StepDefinition {
        pattern: "{string} is switched on again",
        handler: switch_on_again,
    },
    StepDefinition {
        pattern: "with all it kept {string} can read {string} but not \
                  {string}",
        handler: check_kept_reading,
    },
    StepDefinition {
        pattern: "{string} can read {string} and {string}",
        handler: check_reading_both,
    },
    StepDefinition {
        pattern: "{string} also uses the workspace {string}",
        handler: use_other_workspace,
    },
    StepDefinition {
        pattern: "the user takes {string} out of the workspace {string}",
        handler: take_out_of_other_workspace,
    },
    StepDefinition {
        pattern: "only the workspace {string} has a new key",
        handler: check_only_one_new_key,
    },
];
