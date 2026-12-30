use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::agon_talk::AGON_KEY;
use crate::support::requirements::main_agent_world::MainAgentWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_window_file_steps::{
    SENT_CONTENTS, attach_file_to, find_place,
};

const FILES_FOLDER: &str = "/.agon-files/";
const PERMISSION_TO_OPEN: &str = "open each file at its path";

fn tell_agon_with_file(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 0)?;
    let file_name = captured(captures, 1)?;
    let message =
        attach_file_to(world.fleet()?, &text, &file_name, SENT_CONTENTS)?;
    world.hear_words(&message, "It says hello.")
}

fn check_agon_may_open(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let file_name = captured(captures, 0)?;
    let records = world.fleet()?.records_folder();
    let starts = read_agent_starts(records, AGON_KEY)?;
    let start = starts.first().ok_or("Agon was never started")?;
    let place = find_place(&start.prompt, &file_name).unwrap_or_default();
    let may_open = start.prompt.contains(PERMISSION_TO_OPEN);
    if place.contains(FILES_FOLDER) && may_open {
        return Ok(());
    }
    Err(format!("Agon was told {:?}", start.prompt))
}

pub const MAIN_AGENT_FILE_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the user tells Agon {string} with the file {string}",
        handler: tell_agon_with_file,
    },
    StepDefinition {
        pattern: "Agon reads where {string} is and that it may open it",
        handler: check_agon_may_open,
    },
];
