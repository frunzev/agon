use std::sync::Arc;

use agon_modules::devices::NodeError;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::folder_contents::{FolderContents, read_folder_contents};
use crate::support::requirements::chip_machines::{
    ChipMachine, HARDWARE_OR_FILE, NEW_CHIP, OWN_CHIP,
};
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::link_world::LinkWorld;
use crate::support::requirements::machine_key_steps::take_named_machine;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::watched_runs::find_device_id;

const REFUSE: &str = "refuse";
const SET_ASIDE: &str = "set_aside";

#[derive(Debug)]
pub struct MovedData {
    folder: Arc<TempDir>,
    contents_before: FolderContents,
    new_machine_name: String,
}

impl MovedData {
    fn start_new_machine(
        &self,
        other_device_data: &str,
    ) -> Result<ChipMachine, String> {
        let settings = json!({
            "identity_store": HARDWARE_OR_FILE,
            "other_device_data": other_device_data,
        });
        ChipMachine::start_on_folder(
            &self.new_machine_name,
            Arc::clone(&self.folder),
            settings,
            Some(Arc::new(NEW_CHIP)),
        )
    }

    fn read_contents(&self) -> Result<FolderContents, String> {
        read_folder_contents(self.folder.path()).map_err(describe)
    }
}

fn require_moved_data<'a>(
    world: &'a LinkWorld,
    machine_name: &str,
) -> Result<&'a MovedData, String> {
    let moved_data = world.trust.moved_data.as_ref();
    let moved_data = moved_data.ok_or("no data folder was moved")?;
    require_name(machine_name, &moved_data.new_machine_name)?;
    Ok(moved_data)
}

fn move_data_of_paired_machine(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let old_name = captured(captures, 0)?;
    let mut old_machine = ChipMachine::start(
        &old_name,
        HARDWARE_OR_FILE,
        Some(Arc::new(OWN_CHIP)),
    )?;
    old_machine.pair(world.fleet()?)?;

    let folder = old_machine.leave_data_folder();
    let contents = read_folder_contents(folder.path()).map_err(describe)?;
    world.trust.moved_data = Some(MovedData {
        folder,
        contents_before: contents,
        new_machine_name: captured(captures, 1)?,
    });
    Ok(())
}

fn start_with_moved_data(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let moved_data = require_moved_data(world, &captured(captures, 0)?)?;
    let started = moved_data.start_new_machine(REFUSE);
    world.trust.start_refusal = started.err();
    Ok(())
}

fn check_start_refused(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_refusal = NodeError::OtherDeviceData.to_string();
    let refusal = world.trust.start_refusal.take();
    if refusal != Some(expected_refusal) {
        return Err(format!("the start was refused with {refusal:?}"));
    }
    Ok(())
}

fn check_data_unchanged(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let moved_data = require_moved_data(world, &captured(captures, 0)?)?;
    if moved_data.read_contents()? != moved_data.contents_before {
        return Err("the refused start changed the data".to_owned());
    }
    Ok(())
}

fn set_moved_data_aside(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let moved_data = require_moved_data(world, &captured(captures, 0)?)?;
    let machine = moved_data.start_new_machine(SET_ASIDE)?;
    world.trust.asking_machine = Some(machine);
    Ok(())
}

fn check_every_file_kept(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let moved_data = require_moved_data(world, &captured(captures, 0)?)?;
    let kept_contents: Vec<Vec<u8>> =
        moved_data.read_contents()?.into_values().collect();
    for (file_name, content) in &moved_data.contents_before {
        if !kept_contents.contains(content) {
            return Err(format!("{file_name} is gone"));
        }
    }
    Ok(())
}

fn pair_as_own_device(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut machine = take_named_machine(world, captures)?;
    machine.pair(world.fleet()?)?;
    find_device_id(world.fleet()?, &machine.name)?;
    Ok(())
}

fn check_still_paired(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    find_device_id(world.fleet()?, &captured(captures, 0)?)?;
    Ok(())
}

pub const MOVED_DATA_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the data folder of the paired {string} comes to {string}",
        handler: move_data_of_paired_machine,
    },
    StepDefinition {
        pattern: "{string} starts with that data folder",
        handler: start_with_moved_data,
    },
    StepDefinition {
        pattern: "the start is refused, the data belongs to another device",
        handler: check_start_refused,
    },
    StepDefinition {
        pattern: "nothing in the data folder on {string} has changed",
        handler: check_data_unchanged,
    },
    StepDefinition {
        pattern: "the user lets {string} set that data aside",
        handler: set_moved_data_aside,
    },
    StepDefinition {
        pattern: "every file of that data is still on {string}",
        handler: check_every_file_kept,
    },
    StepDefinition {
        pattern: "{string} is paired as a device of its own",
        handler: pair_as_own_device,
    },
    StepDefinition {
        pattern: "{string} is still paired",
        handler: check_still_paired,
    },
];
