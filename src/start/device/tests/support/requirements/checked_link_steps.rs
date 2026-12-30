use agon_modules::devices::{Device, DeviceRole};
use agon_shared::ids::WorkspaceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use uuid::Uuid;

use crate::support::requirements::checked_links::{
    CheckedConnection, LinkEvent, check_link, probe_impostor_dialer,
    probe_swapped_answerer,
};
use crate::support::requirements::link_world::{ConnectionOutcome, LinkWorld};
use crate::support::requirements::paired_machines::pair_machine;
use crate::support::requirements::runners_steps::captured;

fn pair_client_and_runner(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    let workspace_id = WorkspaceId(Uuid::new_v4());
    let runtime = world.runtime_handle()?;
    let client = pair_machine(
        &runtime,
        &client_name,
        DeviceRole::Client,
        workspace_id,
    )?;
    let runner = pair_machine(
        &runtime,
        &runner_name,
        DeviceRole::Runner,
        workspace_id,
    )?;
    let client_point = &client.link_point;
    let runner_point = &runner.link_point;
    client_point.know_devices(vec![runner_point.address()]);
    runner_point.know_devices(vec![client_point.address()]);

    let paired = &mut world.resources.paired;
    paired.insert(client_name, client);
    paired.insert(runner_name, runner);
    Ok(())
}

fn list_paired_devices(world: &LinkWorld) -> Vec<Device> {
    let mut devices = Vec::new();
    for machine in world.resources.paired.values() {
        devices.push(machine.device.clone());
    }
    devices
}

pub fn connect_paired(
    world: &mut LinkWorld,
    dialer_name: &str,
    answerer_name: &str,
) -> Result<ConnectionOutcome, String> {
    let runtime = world.runtime_handle()?;
    let devices = list_paired_devices(world);
    let dialer = world.paired(dialer_name)?;
    let answerer = world.paired(answerer_name)?;
    let checks =
        runtime.block_on(check_link(&dialer.link_point, answerer, devices))?;
    let link_kind = checks.link_kind;
    world.trust.checked_connection = Some(CheckedConnection {
        dialer_name: dialer_name.to_owned(),
        answerer_name: answerer_name.to_owned(),
        checks,
    });
    Ok(ConnectionOutcome::Linked(link_kind))
}

fn checked_connection(
    world: &LinkWorld,
) -> Result<&CheckedConnection, String> {
    let connection = world.trust.checked_connection.as_ref();
    connection.ok_or_else(|| "no paired machines connected".to_owned())
}

fn check_answerer_verified(
    world: &mut LinkWorld,
    answerer_name: &str,
    dialer_name: &str,
) -> Result<(), String> {
    let dialer_id = world.paired(dialer_name)?.device.id.clone();
    let identified = &checked_connection(world)?.checks.identified_dialers;
    if *identified != [dialer_id] {
        return Err(format!(
            "{answerer_name} took the dialer as {identified:?}"
        ));
    }

    let runtime = world.runtime_handle()?;
    let devices = list_paired_devices(world);
    let answerer = world.paired(answerer_name)?;
    let probe = probe_impostor_dialer(&runtime, answerer, devices)?;
    if probe.is_impostor_answered {
        return Err(format!("{answerer_name} answered a key nobody signed"));
    }
    world.trust.impostor_probe = Some(probe);
    Ok(())
}

fn read_signed_key(world: &LinkWorld, name: &str) -> Result<[u8; 32], String> {
    let device = &world.paired(name)?.device;
    let signed_address = device.peer_address.as_ref();
    let signed_address = signed_address.ok_or("the machine signed no key")?;
    Ok(signed_address.address.endpoint_public_key)
}

fn check_dialer_verified(
    world: &mut LinkWorld,
    dialer_name: &str,
    answerer_name: &str,
) -> Result<(), String> {
    let answerer_key = read_signed_key(world, answerer_name)?;
    let reached_key = checked_connection(world)?.checks.reached_key;
    if reached_key != answerer_key {
        return Err(format!(
            "{dialer_name} reached a key {answerer_name} never signed"
        ));
    }

    let runtime = world.runtime_handle()?;
    let dialer = world.paired(dialer_name)?;
    let answerer = world.paired(answerer_name)?;
    let probe =
        probe_swapped_answerer(&runtime, &dialer.link_point, answerer)?;
    if probe.refusal.is_none() || probe.is_attacker_reached {
        return Err(format!(
            "{dialer_name} linked to a swapped key: {probe:?}"
        ));
    }
    world.trust.attacker_probe = Some(probe);
    Ok(())
}

fn check_signed_key_verified(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let verifying_machine = captured(captures, 0)?;
    let proving_machine = captured(captures, 1)?;
    let connection = checked_connection(world)?;
    let is_answerer_check = connection.answerer_name == verifying_machine
        && connection.dialer_name == proving_machine;
    let is_dialer_check = connection.dialer_name == verifying_machine
        && connection.answerer_name == proving_machine;
    if is_answerer_check {
        return check_answerer_verified(
            world,
            &verifying_machine,
            &proving_machine,
        );
    }
    if is_dialer_check {
        return check_dialer_verified(
            world,
            &verifying_machine,
            &proving_machine,
        );
    }
    Err(format!(
        "{verifying_machine} and {proving_machine} did not connect"
    ))
}

fn find_event(
    events: &[LinkEvent],
    wanted: LinkEvent,
) -> Result<usize, String> {
    let position = events.iter().position(|event| *event == wanted);
    position.ok_or_else(|| format!("{wanted:?} never happened: {events:?}"))
}

fn check_no_data_before_checks(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let events = &checked_connection(world)?.checks.events;
    let dialer_checked = find_event(events, LinkEvent::DialerCheckedAnswerer)?;
    let answerer_checked =
        find_event(events, LinkEvent::AnswererCheckedDialer)?;
    let data_sent = find_event(events, LinkEvent::DialerSentData)?;
    let data_read = find_event(events, LinkEvent::AnswererReadData)?;
    let both_checked = dialer_checked.max(answerer_checked);
    if data_sent < dialer_checked || data_read < both_checked {
        return Err(format!("data flowed before both checks: {events:?}"));
    }

    let impostor = world.trust.impostor_probe.as_ref();
    let impostor = impostor.ok_or("no unsigned dialer was tried")?;
    let was_impostor_read =
        impostor.events.contains(&LinkEvent::AnswererReadData);
    if impostor.is_impostor_answered || was_impostor_read {
        return Err(format!(
            "data flowed with an unsigned dialer: {impostor:?}"
        ));
    }
    let attacker = world.trust.attacker_probe.as_ref();
    let attacker = attacker.ok_or("no swapped answerer was tried")?;
    if attacker.is_attacker_reached {
        return Err("the dialer reached a swapped answerer".to_owned());
    }
    Ok(())
}

pub const CHECKED_LINK_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the client {string} and the runner {string} are paired",
        handler: pair_client_and_runner,
    },
    StepDefinition {
        pattern: "{string} verifies the signed key of {string}",
        handler: check_signed_key_verified,
    },
    StepDefinition {
        pattern: "no data flows before both checks pass",
        handler: check_no_data_before_checks,
    },
];
