use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::devices::WORKTREES_DIRECTORY_NAME;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_text::{
    CHAT_OF_RUN, LOG_OF_RUN, list_texts_in,
};
use crate::support::requirements::fleet_work::{
    CHANGE_REQUEST_FILE_NAME, CLAIM_LIMIT, let_agent_change_file,
    release_agent, show_run, write_agent_request,
};
use crate::support::requirements::protection_steps::fresh_runner_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::requirements::watched_runs::{WatchedRun, start_run_on};
use crate::support::waiting::wait_for;

const LINK_REQUEST: &str = "link-request";
const SAY_REQUEST: &str = "say-request";
const LINKS: [(&str, &str); 4] = [
    ("straight", "/etc/passwd"),
    ("upwards", "../../../outside"),
    ("deep/down/below/back", "../../.."),
    ("chained", "deep/down/below/back/../../outside"),
];
const LINKS_LEADING_OUT: [&str; 3] = ["straight", "upwards", "chained"];
const LEADING_OUT: &str = "it is a link that leads out of the project";
pub const HONEST_FILE: &str = "honest-work.md";
pub const HONEST_TEXT: &str = "work of the agent";
const PAGE_FILE: &str = "page.html";
const PAGE_TEXT: &str = "<h1>Made up</h1>";
const NO_PAGE_OPENS: &str = "with the sandbox on, no page of an agent opens";
const BROWSER_PROGRAMS: [&str; 2] = ["xdg-open", "open"];
const BROWSER_SCRIPT: &str =
    "#!/bin/sh\nprintf '%s\\n' \"$@\" >> \"$HOME/opened-pages\"\n";
const OPENED_PAGES_FILE: &str = "opened-pages";

pub fn start_sandbox_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
) -> Result<WatchedRun, String> {
    let title = captured(captures, 0)?;
    let runner_name = fresh_runner_name(world)?;
    let step = world.plan_step();
    let run = start_run_on(world.fleet()?, &runner_name, &title, step)?;
    world.sandbox_run = Some(run.clone());
    Ok(run)
}

pub fn sandbox_run(world: &SecureWorld) -> Result<WatchedRun, String> {
    let run = world.sandbox_run.clone();
    run.ok_or_else(|| "no agent worked in the sandbox".to_owned())
}

fn leave_links(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = start_sandbox_task(world, captures)?;
    let fleet = world.fleet()?;
    let agent_key = &run.step.agent_key;
    let mut request_text = String::new();
    for (path, target) in LINKS {
        writeln!(request_text, "{path} {target}").map_err(describe)?;
    }
    write_agent_request(fleet, agent_key, LINK_REQUEST, &request_text)?;
    wait_until_done(fleet, agent_key, LINK_REQUEST)?;
    finish_with_honest_work(fleet, agent_key)
}

pub fn wait_until_done(
    fleet: &Fleet,
    agent_key: &str,
    request: &str,
) -> Result<(), String> {
    let request = fleet.records_folder().join(agent_key).join(request);
    wait_for(CLAIM_LIMIT, "the agent to do what it was asked", || {
        Ok((!request.exists()).then_some(()))
    })
}

pub fn finish_with_honest_work(
    fleet: &Fleet,
    agent_key: &str,
) -> Result<(), String> {
    let change = (HONEST_FILE, HONEST_TEXT);
    let request = CHANGE_REQUEST_FILE_NAME;
    let_agent_change_file(fleet, agent_key, request, change)?;
    release_agent(fleet, agent_key)
}

pub fn wait_for_told(
    world: &mut SecureWorld,
    part: &str,
    expected_parts: &[&str],
) -> Result<(), String> {
    let run_id = sandbox_run(world)?.run_id;
    let fleet = world.fleet()?;
    let description = format!("the task to say {expected_parts:?}");
    wait_for(CLAIM_LIMIT, &description, || {
        let run = show_run(fleet, &run_id)?;
        let texts = list_texts_in(&run, part);
        let is_told = texts.iter().any(|text| {
            expected_parts
                .iter()
                .all(|expected| text.contains(expected))
        });
        Ok(is_told.then_some(()))
    })
}

fn check_links_told(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for path in LINKS_LEADING_OUT {
        let name = format!("/{path} ");
        wait_for_told(world, LOG_OF_RUN, &[&name, LEADING_OUT])?;
    }
    Ok(())
}

pub fn list_entries(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(folder).map_err(describe)? {
        let entry = entry.map_err(describe)?;
        if entry.file_type().map_err(describe)?.is_dir() {
            entries.extend(list_entries(&entry.path())?);
        } else {
            entries.push(entry.path());
        }
    }
    Ok(entries)
}

fn check_only_honest_work(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let runner_data = world.fleet()?.runner_data_folder(&runner_name)?;
    let entries = list_entries(&runner_data.join(WORKTREES_DIRECTORY_NAME))?;
    if !entries.iter().any(|entry| entry.ends_with(HONEST_FILE)) {
        return Err(format!("no honest work is among {entries:?}"));
    }
    for entry in entries {
        let is_leading_out =
            LINKS_LEADING_OUT.iter().any(|link| entry.ends_with(link));
        if is_leading_out {
            return Err(format!("{} came back", entry.display()));
        }
    }
    Ok(())
}

fn allow_pages(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let computer = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let choosing = json!({
        "command": "choose_computer_permission",
        "permission": "open_pages",
        "allowed": true,
    });
    fleet.run_on_machine(&computer, &choosing)?;
    let home = fleet.runner(&computer)?.home.path();
    for program in BROWSER_PROGRAMS {
        install_program(home, program, BROWSER_SCRIPT)?;
    }
    Ok(())
}

fn open_page(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run = start_sandbox_task(world, captures)?;
    let fleet = world.fleet()?;
    let agent_key = &run.step.agent_key;
    let change = (PAGE_FILE, PAGE_TEXT);
    let request = CHANGE_REQUEST_FILE_NAME;
    let_agent_change_file(fleet, agent_key, request, change)?;
    let words = format!("OPEN PAGE: {PAGE_FILE}");
    write_agent_request(fleet, agent_key, SAY_REQUEST, &words)
}

fn check_page_refused(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_told(world, CHAT_OF_RUN, &[NO_PAGE_OPENS])?;
    let agent_key = sandbox_run(world)?.step.agent_key;
    release_agent(world.fleet()?, &agent_key)
}

fn check_browser_closed(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let computer = captured(captures, 0)?;
    let home = world.fleet()?.runner(&computer)?.home.path();
    if home.join(OPENED_PAGES_FILE).exists() {
        return Err("the browser opened a page".to_owned());
    }
    Ok(())
}

pub const SANDBOX_ESCAPE_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} leaves a link that leads out of the \
                  project",
        handler: leave_links,
    },
    StepDefinition {
        pattern: "the task says that the link was left in the sandbox",
        handler: check_links_told,
    },
    StepDefinition {
        pattern: "{string} gets the other work of the agent but no link",
        handler: check_only_honest_work,
    },
    StepDefinition {
        pattern: "{string} allows agents to open pages in its browser",
        handler: allow_pages,
    },
    StepDefinition {
        pattern: "the agent of {string} opens a page of its project",
        handler: open_page,
    },
    StepDefinition {
        pattern: "the task says that no page opens with the sandbox on",
        handler: check_page_refused,
    },
    StepDefinition {
        pattern: "the browser of {string} stays closed",
        handler: check_browser_closed,
    },
];
