use std::thread::sleep;
use std::time::{Duration, Instant};

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use super::removed_server_steps::read_term;
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const FOLLOWING_LIMIT: Duration = Duration::from_secs(90);
const NOTICING_PERIOD: Duration = Duration::from_secs(20);
const LEADING_PERIOD: Duration = Duration::from_secs(8);
const LOOKING_PAUSE: Duration = Duration::from_millis(500);

fn revoke_on(
    world: &BackupsWorld,
    removed_name: &str,
    revoker_name: &str,
) -> Result<Value, String> {
    let removed_id = world.machine(removed_name)?.read_device_id()?;
    world.machine(revoker_name)?.run(&json!({
        "command": "revoke_device",
        "device_id": removed_id,
    }))
}

fn revoke_running_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let revoker_name = captured(captures, 1)?;
    revoke_on(world, &captured(captures, 0)?, &revoker_name)?;
    world.move_host_to(&revoker_name)
}

fn try_to_revoke_running_server(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let revoked_name = captured(captures, 0)?;
    let refusal = revoke_on(world, &revoked_name, &captured(captures, 1)?);
    world.refusal = refusal.err();
    Ok(())
}

fn check_backup_changed_sides(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let backup = world.machine(&captured(captures, 0)?)?;
    let next = world.machine(&captured(captures, 1)?)?;
    let revoked_id =
        world.machine(&captured(captures, 2)?)?.read_device_id()?;
    wait_for(FOLLOWING_LIMIT, "the backup to change sides", || {
        let source = next.read_server_data()?;
        let copy = backup.read_server_data()?;
        let has_changed = read_term(&copy)? == read_term(&source)?
            && copy["revision"] == source["revision"]
            && copy["devices"][&revoked_id]["revoked"] == true;
        Ok(has_changed.then_some(()))
    })
}

fn check_never_becomes_active(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let machine = world.machine(&name)?;
    let started_at = Instant::now();
    while started_at.elapsed() < NOTICING_PERIOD {
        if machine.read_standing().as_deref() == Ok(ACTIVE_STANDING) {
            return Err(format!("{name} is the app server again"));
        }
        sleep(LOOKING_PAUSE);
    }
    Ok(())
}

fn check_leads_without_a_break(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let started_at = Instant::now();
    while started_at.elapsed() < LEADING_PERIOD {
        world.require_standing(&name, ACTIVE_STANDING)?;
        sleep(LOOKING_PAUSE);
    }
    Ok(())
}

pub const RUNNING_SERVER_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "the user revokes the running {string} on {string}",
        handler: revoke_running_server,
    },
    StepDefinition {
        pattern: "the user tries to revoke the running {string} on {string}",
        handler: try_to_revoke_running_server,
    },
    StepDefinition {
        pattern: "{string} keeps its backup of {string} without {string}",
        handler: check_backup_changed_sides,
    },
    StepDefinition {
        pattern: "{string} does not become the app server",
        handler: check_never_becomes_active,
    },
    StepDefinition {
        pattern: "{string} leads without a break",
        handler: check_leads_without_a_break,
    },
];
