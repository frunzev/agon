use agon_modules::devices::NodeError;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::machine_roles_steps::observe_named_machine;
use crate::support::requirements::machine_roles_world::MachineRolesWorld;

fn start_a_second_time(
    world: &mut MachineRolesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = observe_named_machine(world, captures)?;
    let fleet = world.fleet()?;
    let second_start = fleet.start_process_of(fleet.runner(&machine_name)?);
    world.second_start_refusal = second_start.err();
    Ok(())
}

fn check_already_open(
    world: &mut MachineRolesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected_refusal = NodeError::DataFolderInUse.to_string();
    let refusal = &world.second_start_refusal;
    if *refusal != Some(expected_refusal) {
        return Err(format!("the second start ended with {refusal:?}"));
    }
    Ok(())
}

pub const SECOND_START_STEPS: &[StepDefinition<MachineRolesWorld>] = &[
    StepDefinition {
        pattern: "the app is started a second time on {string}",
        handler: start_a_second_time,
    },
    StepDefinition {
        pattern: "the second start says that the app is already open",
        handler: check_already_open,
    },
];
