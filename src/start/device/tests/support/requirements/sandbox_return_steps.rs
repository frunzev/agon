use std::fs;
use std::path::PathBuf;

use agon_modules::devices::WORKTREES_DIRECTORY_NAME;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::fleet_text::LOG_OF_RUN;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, write_agent_request,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::sandbox_escape_steps::{
    HONEST_FILE, finish_with_honest_work, list_entries, start_sandbox_task,
    wait_for_told, wait_until_done,
};
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::waiting::wait_for;

const SCRIPT_REQUEST: &str = "script-request";
const PERSON_TEXT: &str = "MADE_UP_PASSWORD=typed by a person";
const NEVER_SENT: &str = "its contents never were in the sandbox";
const OWN_REPOSITORY: &str = "it is a repository of its own";

fn let_agent_run(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    script: &str,
) -> Result<String, String> {
    let run = start_sandbox_task(world, captures)?;
    let fleet = world.fleet()?;
    let agent_key = run.step.agent_key;
    write_agent_request(fleet, &agent_key, SCRIPT_REQUEST, script)?;
    wait_until_done(fleet, &agent_key, SCRIPT_REQUEST)?;
    Ok(agent_key)
}

fn save_under_other_name(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hidden_file = captured(captures, 1)?;
    let other_name = captured(captures, 2)?;
    let script = format!(
        "object=$(git rev-parse 'HEAD:{hidden_file}')\n\
         git update-index --add --cacheinfo \"100644,$object,{other_name}\"\n\
         git update-index --skip-worktree '{other_name}'\n"
    );
    let agent_key = let_agent_run(world, captures, &script)?;
    finish_with_honest_work(world.fleet()?, &agent_key)
}

fn start_own_repository(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let folder = captured(captures, 1)?;
    let script = format!(
        "mkdir '{folder}'\ncd '{folder}'\ngit init --quiet\n\
         echo page > index.html\n"
    );
    let agent_key = let_agent_run(world, captures, &script)?;
    finish_with_honest_work(world.fleet()?, &agent_key)
}

fn find_entry(
    world: &mut SecureWorld,
    computer: &str,
    name: &str,
) -> Result<Option<PathBuf>, String> {
    let runner_data = world.fleet()?.runner_data_folder(computer)?;
    let entries = list_entries(&runner_data.join(WORKTREES_DIRECTORY_NAME))?;
    Ok(entries.into_iter().find(|entry| entry.ends_with(name)))
}

fn change_as_person(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hidden_file = captured(captures, 1)?;
    let computer = captured(captures, 2)?;
    let agent_key = let_agent_run(world, captures, "true\n")?;
    let own_file = find_entry(world, &computer, &hidden_file)?;
    let own_file = own_file.ok_or("the hidden file is not there")?;
    fs::write(own_file, PERSON_TEXT).map_err(describe)?;
    finish_with_honest_work(world.fleet()?, &agent_key)
}

fn check_still_written(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hidden_file = captured(captures, 0)?;
    let computer = captured(captures, 1)?;
    let own_file = find_entry(world, &computer, &hidden_file)?;
    let own_file = own_file.ok_or("the hidden file is gone")?;
    let text = fs::read_to_string(own_file).map_err(describe)?;
    if text != PERSON_TEXT {
        return Err("the hidden file changed".to_owned());
    }
    Ok(())
}

fn check_work_arrived(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let computer = captured(captures, 0)?;
    wait_for(CLAIM_LIMIT, "the work of the agent", || {
        Ok(find_entry(world, &computer, HONEST_FILE)?.map(|_| ()))
    })
}

fn check_not_arrived(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    check_work_arrived(world, captures, table)?;
    let computer = captured(captures, 0)?;
    let name = captured(captures, 1)?;
    match find_entry(world, &computer, &name)? {
        Some(entry) => Err(format!("{} came back", entry.display())),
        None => Ok(()),
    }
}

fn check_never_sent_told(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = format!("/{} ", captured(captures, 0)?);
    wait_for_told(world, LOG_OF_RUN, &[&name, NEVER_SENT])
}

fn check_own_repository_told(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = format!("/{} ", captured(captures, 0)?);
    wait_for_told(world, LOG_OF_RUN, &[&name, OWN_REPOSITORY])
}

pub const SANDBOX_RETURN_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} saves the hidden file {string} as \
                  {string}",
        handler: save_under_other_name,
    },
    StepDefinition {
        pattern: "the task says that the contents of {string} never were in \
                  the sandbox",
        handler: check_never_sent_told,
    },
    StepDefinition {
        pattern: "{string} gets the other work of the agent but not {string}",
        handler: check_not_arrived,
    },
    StepDefinition {
        pattern: "the agent of {string} works while a person changes \
                  {string} on {string}",
        handler: change_as_person,
    },
    StepDefinition {
        pattern: "{string} gets the other work of the agent",
        handler: check_work_arrived,
    },
    StepDefinition {
        pattern: "{string} on {string} still holds what the person wrote",
        handler: check_still_written,
    },
    StepDefinition {
        pattern: "the agent of {string} starts a repository of its own in \
                  {string}",
        handler: start_own_repository,
    },
    StepDefinition {
        pattern: "the task says that {string} is a repository of its own",
        handler: check_own_repository_told,
    },
];
