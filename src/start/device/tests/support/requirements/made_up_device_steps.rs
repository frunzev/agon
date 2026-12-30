use agon_modules::devices::{
    Device, DeviceRole, GrantedDevice, sign_device_grant,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{DeviceId, WorkspaceId};
use chrono::Utc;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::requirements::link_world::{ConnectionOutcome, LinkWorld};
use crate::support::requirements::lying_server_steps::{
    CLIENT_ROLE, rewrite_device,
};
use crate::support::requirements::paired_machines::{
    PairedMachine, pair_machine,
};
use crate::support::requirements::runner_network_steps::connect_to_runner;
use crate::support::requirements::runners_steps::captured;

fn make_up_client(
    world: &mut LinkWorld,
    name: &str,
) -> Result<PairedMachine, String> {
    let runtime = world.runtime_handle()?;
    let workspace_id = Uuid::parse_str(&world.fleet()?.workspace_id);
    let workspace_id = WorkspaceId(workspace_id.map_err(describe)?);
    pair_machine(&runtime, name, DeviceRole::Client, workspace_id)
}

fn list_made_up_device(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let made_up = make_up_client(world, &device_name)?;
    let device = made_up.device;
    world.fleet()?.server.rewrite_state(|state| {
        state.devices.insert(device.id.clone(), device);
    })?;
    let link_points = &mut world.resources.link_points;
    link_points.insert(device_name, made_up.link_point);
    Ok(())
}

fn sign_as_a_made_up_approver(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let made_up_approver = DeviceIdentity::generate().map_err(describe)?;
    let approver_id = made_up_approver.device_id();
    rewrite_device(world.fleet()?, &device_name, |device| {
        let granted = GrantedDevice::from(&*device);
        let grant = sign_device_grant(&made_up_approver, &granted, Utc::now());
        device.grant = Some(grant);
        device.approved_by = Some(approver_id.clone());
    })
}

fn let_in_with_its_keys(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.client_name = Some(captured(captures, 0)?);
    let device_name = captured(captures, 1)?;
    world.fleet()?.pair_machine(&device_name, CLIENT_ROLE)
}

fn swap_the_keys(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_name = captured(captures, 0)?;
    let impostor = make_up_client(world, &device_name)?;
    let fleet = world.fleet()?;
    let device_id = DeviceId(fleet.runner(&device_name)?.device_id.clone());
    fleet.server.rewrite_state(|state| {
        if let Some(let_in) = state.devices.remove(&device_id) {
            let swapped = Device {
                approved_by: let_in.approved_by,
                grant: let_in.grant,
                ..impostor.device
            };
            state.devices.insert(swapped.id.clone(), swapped);
        }
    })?;
    let link_points = &mut world.resources.link_points;
    link_points.insert(device_name.clone(), impostor.link_point);
    world.trust.impostor_name = Some(device_name);
    Ok(())
}

fn check_swapped_keys_refused(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let impostor_name = world.trust.impostor_name.take();
    let impostor_name = impostor_name.ok_or("no keys were swapped")?;
    connect_to_runner(world, &impostor_name, &runner_name)?;
    match &world.outcome {
        Some(ConnectionOutcome::Refused(_reason)) => Ok(()),
        outcome => Err(format!("the connection ended as {outcome:?}")),
    }
}

pub const MADE_UP_DEVICE_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the app server lists the device {string} as paired",
        handler: list_made_up_device,
    },
    StepDefinition {
        pattern: "no trusted device signed for {string}",
        handler: sign_as_a_made_up_approver,
    },
    StepDefinition {
        pattern: "{string} signed for the keys of {string}",
        handler: let_in_with_its_keys,
    },
    StepDefinition {
        pattern: "the app server names other keys for {string}",
        handler: swap_the_keys,
    },
    StepDefinition {
        pattern: "{string} refuses a connection with those keys",
        handler: check_swapped_keys_refused,
    },
];
