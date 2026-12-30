use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{Value, json};

use crate::support::requirements::agon_edits::{
    AgonEdit, plan_asking, plan_edit, plan_pushing, plan_rename,
};
use crate::support::requirements::agon_items::{
    PROJECT_KIND, TASK_KIND, create_command, delete_command, find_item,
    list_command, read_listed_items,
};
use crate::support::requirements::agon_talk::write_note;
use crate::support::requirements::main_agent_world::{
    MainAgentWorld, NamedItem,
};
use crate::support::requirements::runners_steps::captured;

const CREATIONS: [(&str, &str, &str); 7] = [
    ("fix the login bug in api", "task", "Fix the login bug"),
    (
        "check the dependencies every night",
        "job",
        "Check dependencies",
    ),
    ("make a workflow: build, test, ship", "workflow", "Release"),
    ("make a skill for releasing the app", "skill", "Release app"),
    (
        "make a rule: never push to main",
        "rule",
        "Never push to main",
    ),
    ("add a project for the api repo", "project", "api"),
    ("make a workspace for acme", "workspace", "acme"),
];
const DELETE_OPENING: &str = "delete the ";
const ASKING_CLOSING: &str = " ask before every push";
const PUSHING_OPENING: &str = "let agents push to ";
const RENAME_OPENING: &str = "rename ";
const RENAME_SEPARATOR: &str = " to ";
const UNCLEAR_QUESTION: &str = "Which project is it for: api or docs?";

pub fn create_requested(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<bool, String> {
    let creation = CREATIONS.iter().find(|creation| creation.0 == request);
    let Some((_, kind, label)) = creation else {
        return Ok(false);
    };
    let creation_command = create_command(world.fleet()?, kind, label)?;
    world.watch_commands(request, &[creation_command])?;
    world.known_item = Some(NamedItem {
        kind: (*kind).to_owned(),
        label: (*label).to_owned(),
    });
    Ok(true)
}

fn look_up_known_item(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(Value, String), String> {
    let known_item = world.known_item()?;
    let look_up = list_command(world.fleet()?, &known_item.kind);
    let listings = world.watch_commands(request, &[look_up])?;
    let item = find_item(&known_item.kind, &listings[0], &known_item.label)?;
    Ok((item, write_note(&json!({ "results": listings }))))
}

pub fn delete_requested(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<bool, String> {
    if !request.starts_with(DELETE_OPENING) {
        return Ok(false);
    }
    let (item, note) = look_up_known_item(world, request)?;
    let kind = world.known_item()?.kind;
    world.watch_commands(&note, &[delete_command(&kind, &item)?])?;
    Ok(true)
}

fn make_edit(
    world: &mut MainAgentWorld,
    note: &str,
    edit: AgonEdit,
) -> Result<(), String> {
    world.watch_commands(note, &[edit.command])?;
    world.expected_change =
        Some((edit.changed_field.to_owned(), edit.changed_to));
    Ok(())
}

pub fn rename_requested(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<bool, String> {
    let names = request
        .strip_prefix(RENAME_OPENING)
        .and_then(|names| names.split_once(RENAME_SEPARATOR));
    let Some((_, new_name)) = names else {
        return Ok(false);
    };
    let (item, note) = look_up_known_item(world, request)?;
    let kind = world.known_item()?.kind;
    make_edit(world, &note, plan_rename(&kind, &item, new_name)?)?;
    world.known_item = Some(NamedItem {
        kind,
        label: new_name.to_owned(),
    });
    Ok(true)
}

pub fn edit_requested(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let (item, note) = look_up_known_item(world, request)?;
    let kind = world.known_item()?.kind;
    let edit = if request.ends_with(ASKING_CLOSING) {
        plan_asking(&kind, &item)?
    } else if request.starts_with(PUSHING_OPENING) {
        plan_pushing(&item)
    } else {
        plan_edit(world.fleet()?, &kind, &item)?
    };
    make_edit(world, &note, edit)
}

pub fn ask_for_the_project(
    world: &mut MainAgentWorld,
    request: &str,
) -> Result<(), String> {
    let look_up = list_command(world.fleet()?, PROJECT_KIND);
    let listings = world.watch_commands(request, &[look_up])?;
    let note = write_note(&json!({ "results": listings }));
    world.hear_words(&note, UNCLEAR_QUESTION)
}

fn save_two_projects(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.save_item(PROJECT_KIND, &captured(captures, 0)?)?;
    world.save_item(PROJECT_KIND, &captured(captures, 1)?)
}

fn save_known_item(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.save_item(&captured(captures, 0)?, &captured(captures, 1)?)
}

fn check_project_question(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let words = world.read_last_words()?;
    let project_names = world.list_items(PROJECT_KIND)?.to_string();
    for name in ["api", "docs"] {
        if !words.contains(name) || !project_names.contains(name) {
            return Err(format!("Agon asked {words:?}"));
        }
    }
    Ok(())
}

fn check_no_task(
    world: &mut MainAgentWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let listing = world.list_items(TASK_KIND)?;
    if read_listed_items(TASK_KIND, &listing).is_empty() {
        return Ok(());
    }
    Err(format!("a task was saved: {listing}"))
}

fn check_created(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = captured(captures, 0)?;
    let known_item = world.known_item()?;
    if known_item.kind != kind {
        return Err(format!("Agon created a {}", known_item.kind));
    }
    world.find_saved_item(&kind, &known_item.label)?;
    Ok(())
}

fn check_changed(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = captured(captures, 0)?;
    let item = world.find_saved_item(&kind, &captured(captures, 1)?)?;
    let change = world.expected_change.as_ref();
    let (field, expected) = change.ok_or("Agon changed nothing")?;
    if item.pointer(field) == Some(expected) {
        return Ok(());
    }
    Err(format!("{field} is not {expected} in {item}"))
}

fn check_no_second(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = captured(captures, 0)?;
    let label = world.known_item()?.label;
    let item = world.find_saved_item(&kind, &label)?;
    let listing = world.list_items(&kind)?;
    let mut same_names = 0;
    for listed in read_listed_items(&kind, &listing) {
        let has_same_name =
            listed["name"] == item["name"] && listed["title"] == item["title"];
        same_names += usize::from(has_same_name);
    }
    if same_names == 1 {
        return Ok(());
    }
    Err(format!("{same_names} are saved: {listing}"))
}

fn check_deleted(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let kind = captured(captures, 0)?;
    match world.find_saved_item(&kind, &captured(captures, 1)?) {
        Ok(item) => Err(format!("{item} is still saved")),
        Err(_) => Ok(()),
    }
}

fn check_still_saved(
    world: &mut MainAgentWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.find_saved_item(&captured(captures, 0)?, &captured(captures, 1)?)?;
    Ok(())
}

pub const ITEM_STEPS: &[StepDefinition<MainAgentWorld>] = &[
    StepDefinition {
        pattern: "the projects {string} and {string} exist",
        handler: save_two_projects,
    },
    StepDefinition {
        pattern: "the {word} {string} exists",
        handler: save_known_item,
    },
    StepDefinition {
        pattern: "Agon asks which project it is for",
        handler: check_project_question,
    },
    StepDefinition {
        pattern: "no task is saved until the user answers",
        handler: check_no_task,
    },
    StepDefinition {
        pattern: "a {word} matching the request is saved",
        handler: check_created,
    },
    StepDefinition {
        pattern: "the {word} {string} is saved with that change",
        handler: check_changed,
    },
    StepDefinition {
        pattern: "no second {word} is saved",
        handler: check_no_second,
    },
    StepDefinition {
        pattern: "the {word} {string} is no longer saved",
        handler: check_deleted,
    },
    StepDefinition {
        pattern: "the {word} {string} is still saved",
        handler: check_still_saved,
    },
];
