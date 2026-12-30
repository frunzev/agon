use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::run_task::device::runner_bridge_properties::unread_flood::flood_unread_watch;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_world::{
    TaskWindowWorld, UnreadFlood,
};

const FLOODING_EVENTS: usize = 10;

fn change_program(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.program = Some(captured(captures, 0)?);
    Ok(())
}

fn require_changed_program(
    world: &TaskWindowWorld,
    computer: &str,
) -> Result<(), String> {
    if world.program.as_deref() == Some(computer) {
        return Ok(());
    }
    Err(format!("the app on {computer} was not changed"))
}

fn watch_changed_program(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_changed_program(world, &captured(captures, 1)?)?;
    world.last_title = Some(captured(captures, 0)?);
    Ok(())
}

fn send_without_end(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_changed_program(world, &captured(captures, 0)?)?;
    world.last_title()?;
    world.unread_flood = Some(flood_unread_watch(FLOODING_EVENTS)?);
    Ok(())
}

fn require_flood(world: &TaskWindowWorld) -> Result<&UnreadFlood, String> {
    let flood = world.unread_flood.as_ref();
    flood.ok_or_else(|| "nothing was sent".to_owned())
}

fn check_held_back(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let flood = require_flood(world)?;
    if flood.is_held_back() {
        return Ok(());
    }
    let count = flood.taken_in_unread.len();
    Err(format!("the device took in {count} events unread"))
}

fn check_whole(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    if require_flood(world)?.is_whole() {
        return Ok(());
    }
    Err("live words are missing or out of order".to_owned())
}

pub const UNREAD_FLOOD_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the app on {string} was changed to send without end",
        handler: change_program,
    },
    StepDefinition {
        pattern: "the user watches the task {string} on {string}",
        handler: watch_changed_program,
    },
    StepDefinition {
        pattern: "{string} sends live words while nobody reads them",
        handler: send_without_end,
    },
    StepDefinition {
        pattern: "the device of the user takes in only the first of them",
        handler: check_held_back,
    },
    StepDefinition {
        pattern: "every live word is there in order once the user reads on",
        handler: check_whole,
    },
];
