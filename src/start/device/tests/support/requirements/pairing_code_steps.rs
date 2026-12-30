use agon_modules::devices::{PairingCode, list_known_callers};
use agon_shared::clock::Clock;
use chrono::TimeDelta;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::network_task_steps::is_listed;
use crate::support::requirements::runners_steps::captured;

const JOINING_ROLE: &str = "runner";

fn is_code_open(
    world: &mut CommunicationWorld,
    session: &Value,
) -> Result<bool, String> {
    let code = read_text(session, "/display_code")?;
    let code = PairingCode::parse(&code).map_err(describe)?;
    let now = world.server_clock.now();
    let state = world.fleet()?.server.read_stored_state()?;
    Ok(list_known_callers(&state, now).open_codes.contains(&code))
}

fn show_code(world: &mut CommunicationWorld) -> Result<Value, String> {
    let session = world.fleet()?.start_pairing_session()?;
    if !is_code_open(world, &session)? {
        return Err("the new code lets in nobody".to_owned());
    }
    world.shown_session = Some(session.clone());
    Ok(session)
}

fn join_with_shown_code(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let session = show_code(world)?;
    let fleet = world.fleet()?;
    fleet
        .try_code(&machine_name, JOINING_ROLE, &session)
        .map(|_joining| ())
}

fn show_code_earlier(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    show_code(world)?;
    let minutes = captures.numbers.first().ok_or("no time is given")?;
    let minutes = i64::try_from(*minutes).map_err(describe)?;
    world.server_clock.move_forward(TimeDelta::minutes(minutes));
    Ok(())
}

fn use_shown_code(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let session = world.shown_session.clone().ok_or("no code was shown")?;
    let fleet = world.fleet()?;
    let joined = fleet.try_code(&machine_name, JOINING_ROLE, &session);
    world.join_attempt = Some(joined);
    Ok(())
}

fn check_no_answer(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let attempt = world.join_attempt.as_ref().ok_or("nobody tried")?;
    if attempt.is_ok() {
        return Err(format!("{machine_name} got in: {attempt:?}"));
    }
    let session = world.shown_session.clone().ok_or("no code was shown")?;
    if is_code_open(world, &session)? {
        return Err(format!("the code still answers {machine_name}"));
    }
    Ok(())
}

fn answer_that_words_differ(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let pending = world.pending_join.as_mut().ok_or("nothing asked")?;
    if pending.name != machine_name {
        return Err(format!("{machine_name} did not ask to join"));
    }
    let refusal = json!({ "command": "refuse_join_words" });
    pending.process.run(&refusal).map(|_nothing| ())
}

fn check_no_more_approval(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 1)?;
    let pending = world.pending_join.as_ref().ok_or("nothing asked")?;
    let session = pending.session.clone();
    let fleet = world.fleet()?;
    let workspace_id = fleet.workspace_id.clone();
    if fleet.approve_session(&session, &workspace_id).is_ok() {
        return Err(format!("{machine_name} was still approved"));
    }
    if is_listed(world, &machine_name)? {
        return Err(format!("{machine_name} is paired"));
    }
    Ok(())
}

fn check_asking_again(
    world: &mut CommunicationWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let refused = world.pending_join.take().ok_or("nothing asked")?;
    let fleet = world.fleet()?;
    let pending = fleet.ask_once_more(refused, JOINING_ROLE)?;
    let workspace_id = fleet.workspace_id.clone();
    fleet.approve_join(pending, &workspace_id)
}

pub const PAIRING_CODE_STEPS: &[StepDefinition<CommunicationWorld>] = &[
    StepDefinition {
        pattern: "the user answers on {string} that the words differ",
        handler: answer_that_words_differ,
    },
    StepDefinition {
        pattern: "{string} can no longer approve {string}",
        handler: check_no_more_approval,
    },
    StepDefinition {
        pattern: "{string} can ask again with a new pairing code",
        handler: check_asking_again,
    },
    StepDefinition {
        pattern: "{string} asked to join with a pairing code",
        handler: join_with_shown_code,
    },
    StepDefinition {
        pattern: "{string} showed a pairing code {int} minutes ago",
        handler: show_code_earlier,
    },
    StepDefinition {
        pattern: "the machine {string} uses the same code",
        handler: use_shown_code,
    },
    StepDefinition {
        pattern: "{string} uses that code",
        handler: use_shown_code,
    },
    StepDefinition {
        pattern: "{string} gets no answer",
        handler: check_no_answer,
    },
];
