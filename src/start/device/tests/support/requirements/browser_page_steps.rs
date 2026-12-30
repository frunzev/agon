use std::fs;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;

use crate::support::error_description::describe;
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::project_files_world::ProjectFilesWorld;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_file_agents::{
    place_in_repository, task_title,
};
use crate::support::waiting::wait_for;

const BROWSER_PROGRAMS: [&str; 2] = ["xdg-open", "open"];
const BROWSER_SCRIPT: &str = "#!/bin/sh\n\
    for given in \"$@\"; do page=$given; done\n\
    printf '%s\\n' \"$page\" >> \"$HOME/opened-pages\"\n";
const OPENED_PAGES_FILE: &str = "opened-pages";
const PAGE_TEXT: &str = "<h1>Landing page</h1>";
const HOME_PREFIX: &str = "~/";
const TIME_FOR_A_LATE_PAGE: Duration = Duration::from_secs(1);

fn locate_opened_pages(
    world: &mut ProjectFilesWorld,
    computer: &str,
) -> Result<PathBuf, String> {
    let home = world.fleet()?.runner(computer)?.home.path();
    Ok(home.join(OPENED_PAGES_FILE))
}

fn allow_pages(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let choosing = json!({
        "command": "choose_computer_permission",
        "permission": "open_pages",
        "allowed": true,
    });
    let computer = captured(captures, 0)?;
    world.fleet()?.run_on_machine(&computer, &choosing)?;
    Ok(())
}

fn install_browser(world: &mut ProjectFilesWorld) -> Result<(), String> {
    let computer = world.agents.agent(&task_title(world)?)?.runner_name;
    let home = world.fleet()?.runner(&computer)?.home.path().to_path_buf();
    for program in BROWSER_PROGRAMS {
        install_program(&home, program, BROWSER_SCRIPT)?;
    }
    Ok(())
}

fn ask_to_open_page(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    install_browser(world)?;
    let title = task_title(world)?;
    let path = place_in_repository(world, &captured(captures, 0)?)?;
    let write =
        json!({ "order": "write_file", "path": path, "text": PAGE_TEXT });
    world.agents.order(&title, &write)?;
    let page = world.agents.agent(&title)?.folder.join(&path);
    wait_for(CLAIM_LIMIT, "the agent to write the page", || {
        Ok(page.is_file().then_some(()))
    })?;
    say_open_page(world, &title, &path)
}

fn ask_to_open_outside_page(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    install_browser(world)?;
    let title = task_title(world)?;
    let named = captured(captures, 0)?;
    let name = named.strip_prefix(HOME_PREFIX).ok_or("not in the home")?;
    let computer = world.agents.agent(&title)?.runner_name;
    let page = world.fleet()?.runner(&computer)?.home.path().join(name);
    fs::write(&page, PAGE_TEXT).map_err(describe)?;
    say_open_page(world, &title, &page.display().to_string())
}

fn say_open_page(
    world: &mut ProjectFilesWorld,
    title: &str,
    path: &str,
) -> Result<(), String> {
    let request = "Open it in the browser";
    world.agents.send_message(title, request)?;
    let heard = json!({ "message": request });
    world.agents.wait_until_heard(title, &heard)?;
    let answer = format!("OPEN PAGE: {path}");
    let say = json!({ "order": "say", "text": answer });
    world.agents.order(title, &say)
}

fn check_page_opened(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let opened_pages = locate_opened_pages(world, &captured(captures, 0)?)?;
    let title = task_title(world)?;
    let path = place_in_repository(world, &captured(captures, 1)?)?;
    let page = world.agents.agent(&title)?.folder.join(path);
    let page = page.canonicalize().map_err(describe)?;
    let expected = format!("{}\n", page.display());
    wait_for(CLAIM_LIMIT, "the browser to open the page", || {
        let opened = fs::read_to_string(&opened_pages).unwrap_or_default();
        Ok((opened == expected).then_some(()))
    })
}

fn check_nothing_opened(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    sleep(TIME_FOR_A_LATE_PAGE);
    let opened_pages = locate_opened_pages(world, &captured(captures, 0)?)?;
    if opened_pages.exists() {
        return Err("the browser opened a page".to_owned());
    }
    Ok(())
}

fn check_user_told(
    world: &mut ProjectFilesWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = task_title(world)?;
    world
        .agents
        .wait_for_agent_text(&title, &captured(captures, 0)?)
}

pub const BROWSER_PAGE_STEPS: &[StepDefinition<ProjectFilesWorld>] = &[
    StepDefinition {
        pattern: "{string} lets agents open pages in the browser",
        handler: allow_pages,
    },
    StepDefinition {
        pattern: "the user asks the agent to open its page {string} in the \
                  browser",
        handler: ask_to_open_page,
    },
    StepDefinition {
        pattern: "the user asks the agent to open the page {string} in the \
                  browser",
        handler: ask_to_open_outside_page,
    },
    StepDefinition {
        pattern: "the browser of {string} opens {string}",
        handler: check_page_opened,
    },
    StepDefinition {
        pattern: "the browser of {string} opens nothing",
        handler: check_nothing_opened,
    },
    StepDefinition {
        pattern: "the user is told to turn on {string}",
        handler: check_user_told,
    },
    StepDefinition {
        pattern: "the user is told that {string}",
        handler: check_user_told,
    },
];
