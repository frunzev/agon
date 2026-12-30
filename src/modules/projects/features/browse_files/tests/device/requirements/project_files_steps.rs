use orchestration_requirements::feature_model::{DataTable, Feature};
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;

use super::task_file_steps::TASK_FILE_STEPS;
use crate::hide_files::device::requirements::project_hiding_steps::PROJECT_HIDING_STEPS;
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
pub use crate::support::requirements::bound_features::PROJECT_FILES_FEATURE;
use crate::support::requirements::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::support::requirements::browser_page_steps::BROWSER_PAGE_STEPS;
use crate::support::requirements::fleet_text::contains_text;
use crate::support::requirements::machine_communication_steps::join_step_tables;
use crate::support::requirements::project_files_world::{
    MAIN_BRANCH, OpenedPlace, ProjectFilesWorld, wait_until_reachable,
};
use crate::support::requirements::project_folder_steps::{
    FOLDER_FILE_NAMES, PROJECT_FOLDER_STEPS, THIS_COMPUTER_NAME,
};
use crate::support::requirements::runners_steps::captured;

const ROOT_FOLDER: &str = "";
const CLIENT_ROLE: &str = "client";

fn open_folder(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let folder = captured(captures, 0)?;
    let project_name = captured(captures, 1)?;
    let place = OpenedPlace::Folder(&folder);
    world.open_as_user(&project_name, MAIN_BRANCH, place)
}

fn open_file(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    let project_name = captured(captures, 1)?;
    let place = OpenedPlace::File(&path);
    world.open_as_user(&project_name, MAIN_BRANCH, place)
}

fn open_file_on_branch(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let path = captured(captures, 0)?;
    let branch = captured(captures, 1)?;
    let project_name = world.last_project_name()?;
    world.open_as_user(&project_name, &branch, OpenedPlace::File(&path))
}

fn open_files_on_this_computer(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let project_name = captured(captures, 0)?;
    let root = OpenedPlace::Folder(ROOT_FOLDER);
    world.open_as(THIS_COMPUTER_NAME, &project_name, MAIN_BRANCH, root)
}

fn open_files_from_client(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    let project_name = captured(captures, 1)?;
    let fleet = world.fleet()?;
    fleet.pair_machine(&client_name, CLIENT_ROLE)?;
    wait_until_reachable(fleet, &client_name)?;
    let root = OpenedPlace::Folder(ROOT_FOLDER);
    world.open_as(&client_name, &project_name, MAIN_BRANCH, root)
}

fn place_client_outside_workspace(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let client_name = captured(captures, 0)?;
    world.fleet()?.pair_client_elsewhere(&client_name)
}

fn open_file_from_machine(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let path = captured(captures, 1)?;
    let project_name = captured(captures, 2)?;
    let place = OpenedPlace::File(&path);
    world.open_as(&machine_name, &project_name, MAIN_BRANCH, place)
}

fn check_listing_order(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected = [captured(captures, 0)?, captured(captures, 1)?];
    let listed = world.read_listed_names()?;
    if listed != expected {
        return Err(format!("the app lists {listed:?}"));
    }
    Ok(())
}

fn check_listed_name(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let expected = captured(captures, 0)?;
    let listed = world.read_listed_names()?;
    if !listed.contains(&expected) {
        return Err(format!("the app lists {listed:?}"));
    }
    Ok(())
}

fn check_folder_files_listed(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let listed = world.read_listed_names()?;
    if listed != FOLDER_FILE_NAMES {
        return Err(format!("the app lists {listed:?}"));
    }
    Ok(())
}

fn check_shown_text(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown = read_text(&world.read_answer()?, "/preview/text")?;
    if shown != captured(captures, 0)? {
        return Err(format!("the app shows {shown:?}"));
    }
    Ok(())
}

fn check_server_holds_no_content(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let shown = read_text(&world.read_answer()?, "/preview/text")?;
    let state = world.fleet()?.server.read_stored_state()?;
    let stored_bytes = serde_json::to_vec(&state).map_err(describe)?;
    if contains_text(&stored_bytes, &shown) {
        return Err("the app server holds the file's content".to_owned());
    }
    Ok(())
}

fn check_opening_refused(
    world: &mut ProjectFilesWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    match world.read_answer() {
        Ok(shown) => Err(format!("the app shows {shown}")),
        Err(_refusal) => Ok(()),
    }
}

const OPENING_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "the user opens the folder {string} of {string}",
        handler: open_folder,
    },
    StepDefinition {
        pattern: "the user opens the file {string} of {string}",
        handler: open_file,
    },
    StepDefinition {
        pattern: "the user opens {string} on the branch {string}",
        handler: open_file_on_branch,
    },
    StepDefinition {
        pattern: "the user opens the files of {string} on this computer",
        handler: open_files_on_this_computer,
    },
    StepDefinition {
        pattern: "the client {string} opens the files of {string}",
        handler: open_files_from_client,
    },
    StepDefinition {
        pattern: "the client {string} is not in {string}",
        handler: place_client_outside_workspace,
    },
    StepDefinition {
        pattern: "{string} opens the file {string} of {string}",
        handler: open_file_from_machine,
    },
];

const SHOWN_FILE_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "the app lists {string} first and then {string}",
        handler: check_listing_order,
    },
    StepDefinition {
        pattern: "the app lists {string}",
        handler: check_listed_name,
    },
    StepDefinition {
        pattern: "the app lists the files of {string}",
        handler: check_folder_files_listed,
    },
    StepDefinition {
        pattern: "the app on {string} lists the files of {string}",
        handler: check_folder_files_listed,
    },
    StepDefinition {
        pattern: "the app shows {string}",
        handler: check_shown_text,
    },
    StepDefinition {
        pattern: "the app server receives no content of {string}",
        handler: check_server_holds_no_content,
    },
    StepDefinition {
        pattern: "the request is refused",
        handler: check_opening_refused,
    },
];

pub fn list_project_files_steps() -> Vec<StepDefinition<ProjectFilesWorld>> {
    join_step_tables(&[
        PROJECT_FOLDER_STEPS,
        OPENING_STEPS,
        SHOWN_FILE_STEPS,
        TASK_FILE_STEPS,
        BROWSER_PAGE_STEPS,
        PROJECT_HIDING_STEPS,
    ])
}

pub fn load_project_files_feature() -> Result<Feature, String> {
    load_requirement_feature(PROJECT_FILES_FEATURE).map_err(describe)
}

fn run_project_files_scenarios(tag: &str) -> Result<(), String> {
    let feature = load_project_files_feature()?;
    let steps = list_project_files_steps();
    run_tagged_scenarios(&feature, tag, &steps, ProjectFilesWorld::default)
        .map_err(describe)
}

#[test]
fn project_files_runner_scenarios_pass() -> Result<(), String> {
    run_project_files_scenarios(RUNNER_TAG)
}

#[test]
fn project_files_server_scenarios_pass() -> Result<(), String> {
    run_project_files_scenarios(SERVER_TAG)
}
