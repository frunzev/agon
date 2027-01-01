use std::mem;
use std::time::Duration;

use agon_modules::devices::{AuditEntry, append_entry, sign_server_term};
use agon_shared::encryption::DeviceIdentity;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use super::hacked_server_steps::change_server_data;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::waiting::wait_for;

const CLAIMED_LEAD: u64 = 10;
const SHOWING_LIMIT: Duration = Duration::from_secs(90);

fn take_over_with_shorter_log(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let signer = world.machine(&machine_name)?.read_server_identity()?;
    let mut left_out = None;
    change_server_data(world, &machine_name, |state, own| {
        let mut entries = mem::take(&mut state.audit_log).into_iter();
        left_out = entries.next().map(|entry| entry.hash);
        state.audit_log = sign_all_again(entries, &signer);
        let term = state.server_group.term.clone();
        let term = term.ok_or("the app server has no term")?;
        let next_number = term.number + CLAIMED_LEAD;
        state.server_group.term =
            Some(sign_server_term(own, next_number, signer.device_id()));
        Ok(())
    })?;
    world.left_out_hash = left_out;
    Ok(())
}

fn sign_all_again(
    entries: impl Iterator<Item = AuditEntry>,
    signer: &DeviceIdentity,
) -> Vec<AuditEntry> {
    let mut chain = Vec::new();
    for entry in entries {
        let (event, detail) = (entry.event, entry.detail);
        chain.push(append_entry(&chain, signer, event, detail, entry.at));
    }
    chain
}

fn check_still_shows_event(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let machine = world.machine(&machine_name)?;
    let hash = world.left_out_hash.as_ref();
    let hash = hash.ok_or("the log lost no event")?;
    let description = format!("{machine_name} to show the left out event");
    wait_for(SHOWING_LIMIT, &description, || {
        let Ok(log) = machine.run(&json!({ "command": "list_audit" })) else {
            return Ok(None);
        };
        let is_in_log = holds_hash(&log["entries"], hash);
        let is_shown_apart = holds_hash(&log["left_out"], hash);
        Ok((!is_in_log && is_shown_apart).then_some(()))
    })
}

fn holds_hash(entries: &Value, hash: &str) -> bool {
    let mut entries = entries.as_array().into_iter().flatten();
    entries.any(|entry| entry["hash"] == hash)
}

pub const REWRITTEN_LOG_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} takes over again with a log without \
                  its first event",
        handler: take_over_with_shorter_log,
    },
    StepDefinition {
        pattern: "the log on {string} still shows that event as left out",
        handler: check_still_shows_event,
    },
];
