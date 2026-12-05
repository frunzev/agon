use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::Value;

use crate::fleet_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::fleet_text::describe;
use crate::fleet_work::{release_agent, wait_for_step_status};
use crate::runners_steps::captured;
use crate::secure_world::SecureWorld;
use crate::watched_runs::{WatchedRun, start_run_on};

const TOKEN_KEY_PART: &str = "token";
const DONE_STATUS: &str = "done";

fn start_run(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let title = captured(captures, 1)?;
    let step = world.plan_step();
    let fleet = world.fleet()?;
    let watched = start_run_on(fleet, &runner_name, &title, step)?;
    world.token_run = Some(watched);
    Ok(())
}

fn token_run(world: &SecureWorld) -> Result<WatchedRun, String> {
    let watched = world.token_run.clone();
    watched.ok_or_else(|| "no run was started".to_owned())
}

fn find_token_part(stored: &Value) -> Option<Value> {
    match stored {
        Value::Object(fields) => {
            for (name, field) in fields {
                if name.contains(TOKEN_KEY_PART) && !field.is_null() {
                    return Some(field.clone());
                }
                if let Some(found) = find_token_part(field) {
                    return Some(found);
                }
            }
            None
        }
        Value::Array(entries) => entries.iter().find_map(find_token_part),
        _ => None,
    }
}

fn read_run_token(
    world: &mut SecureWorld,
    run_id: &str,
) -> Result<Option<Value>, String> {
    let stored_state = world.fleet()?.server.read_stored_state()?;
    let stored_run = stored_state
        .runs
        .values()
        .find(|record| record.run.id.0.to_string() == run_id)
        .ok_or("the app server holds no such run")?;
    let stored_run = serde_json::to_value(stored_run).map_err(describe)?;
    Ok(find_token_part(&stored_run))
}

fn collect_texts(token: &Value, texts: &mut Vec<String>) {
    match token {
        Value::String(text) => texts.push(text.clone()),
        Value::Array(entries) => {
            for entry in entries {
                collect_texts(entry, texts);
            }
        }
        Value::Object(fields) => {
            for field in fields.values() {
                collect_texts(field, texts);
            }
        }
        _ => {}
    }
}

fn check_token_scope(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = token_run(world)?;
    let token = read_run_token(world, &watched.run_id)?;
    let token = token.ok_or("the app server gave the run no token")?;
    let mut token_texts = Vec::new();
    collect_texts(&token, &mut token_texts);
    let names_project_repository = token_texts
        .iter()
        .any(|text| text == LOCAL_REPOSITORY_ADDRESS);
    if !names_project_repository {
        return Err(format!("the run token opens {token_texts:?}"));
    }
    Ok(())
}

fn check_token_ends(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let watched = token_run(world)?;
    if read_run_token(world, &watched.run_id)?.is_none() {
        return Err("the run has no token to stop".to_owned());
    }
    let fleet = world.fleet()?;
    release_agent(fleet, &watched.step.agent_key)?;
    wait_for_step_status(
        fleet,
        &watched.run_id,
        &watched.step.name,
        DONE_STATUS,
    )?;
    match read_run_token(world, &watched.run_id)? {
        Some(token) => Err(format!("the ended run still holds {token}")),
        None => Ok(()),
    }
}

pub const RUN_TOKEN_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the runner {string} starts a run of {string}",
        handler: start_run,
    },
    StepDefinition {
        pattern: "the run gets a token for its project's repos only",
        handler: check_token_scope,
    },
    StepDefinition {
        pattern: "the token stops working when the run ends",
        handler: check_token_ends,
    },
];
