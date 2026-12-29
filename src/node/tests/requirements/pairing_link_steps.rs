use std::time::Duration;

use orchestration_node::server_address::ServerAddress;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::announcement_steps::ANNOUNCEMENT_STEPS;
use crate::backup_machines::BackupMachine;
use crate::backups_steps::BACKUP_COPY_STEPS;
use crate::backups_world::BackupsWorld;
use crate::bound_features::SERVER_TAG;
use crate::fleet_text::{describe, read_text};
use crate::machine_communication_steps::join_step_tables;
use crate::runners_steps::captured;
use crate::waiting::wait_for;

pub const PAIRING_FEATURE: &str = "pairing.feature";
const NOTING_LIMIT: Duration = Duration::from_secs(30);

fn change_address(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.machine_mut(&machine_name)?.start_elsewhere()?;

    let machine = world.machine(&machine_name)?;
    let new_address = ServerAddress::parse(&machine.read_hosted_address()?)
        .map_err(describe)?;
    let new_places = json!(new_address.direct_addresses());
    wait_for(NOTING_LIMIT, "the new address to be noted", || {
        let server_data = machine.read_server_data()?;
        let member = &server_data["server_group"]["members"][0];
        let is_noted = member["address"]["direct_addresses"] == new_places;
        Ok(is_noted.then_some(()))
    })
}

fn check_linked_address(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let showing = world.machine(&captured(captures, 0)?)?;
    let session = showing.run(&json!({ "command": "start_pairing" }))?;
    let linked_address = read_text(&session, "/server_address")?;

    let serving = world.machine(&captured(captures, 1)?)?;
    let current_address = serving.read_hosted_address()?;
    if linked_address != current_address {
        return Err(format!(
            "the link holds {linked_address}, not {current_address}"
        ));
    }
    world.shown_pairing = Some(session);
    Ok(())
}

fn join_with_link(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let joining_name = captured(captures, 0)?;
    let session = world.shown_pairing.as_ref().ok_or("no link was shown")?;
    BackupMachine::start()?.ask_to_join(&joining_name, session)
}

const PAIRING_LINK_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the address of {string} changes",
        handler: change_address,
    },
    StepDefinition {
        pattern: "the pairing link of {string} holds the address of {string}",
        handler: check_linked_address,
    },
    StepDefinition {
        pattern: "{string} can join with that link",
        handler: join_with_link,
    },
];

pub fn list_pairing_steps() -> Vec<StepDefinition<BackupsWorld>> {
    join_step_tables(&[
        ANNOUNCEMENT_STEPS,
        BACKUP_COPY_STEPS,
        PAIRING_LINK_STEPS,
    ])
}

#[test]
fn pairing_server_scenarios_pass() -> Result<(), String> {
    let feature =
        load_requirement_feature(PAIRING_FEATURE).map_err(describe)?;
    let steps = list_pairing_steps();
    run_tagged_scenarios(&feature, SERVER_TAG, &steps, BackupsWorld::default)
        .map_err(describe)
}
