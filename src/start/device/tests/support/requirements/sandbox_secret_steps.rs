use std::fs;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::requirements::fleet_work::STEP_ALLOWED_HOST;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::sandbox_limit_steps::sandbox_engine;
use crate::support::requirements::sandbox_view_steps::read_what_agent_saw;
use crate::support::requirements::secure_world::SecureWorld;

const OPEN_FILE: &str = "notes.md";
const OLD_OPEN_TEXT: &str = "an old note for everybody";
const NEW_OPEN_TEXT: &str = "a new note for everybody";
const OLD_HIDDEN_TEXT: &str = "MADE_UP_PASSWORD=first";
const NEW_HIDDEN_TEXT: &str = "MADE_UP_PASSWORD=second";
const VERSIONS: [(&str, &str); 2] = [
    (OLD_OPEN_TEXT, OLD_HIDDEN_TEXT),
    (NEW_OPEN_TEXT, NEW_HIDDEN_TEXT),
];
const GATE_SETTING: &str = "proxy.sandbox";
const WEB_ADDRESS_START: &str = "http://";
const GATE_REFUSAL: &str = "HTTP/1.1 403 ";
const GATE_ANSWER_LIMIT: Duration = Duration::from_secs(20);

fn commit_hidden_file(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hidden_file = captured(captures, 0)?;
    let origin = world.fleet()?.origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let origin = origin.display().to_string();
    let copy = TempDir::new().map_err(describe)?;
    let folder = copy.path();
    run_git(folder, &["clone", "--quiet", &origin, "."])?;
    for (open_text, hidden_text) in VERSIONS {
        fs::write(folder.join(OPEN_FILE), open_text).map_err(describe)?;
        fs::write(folder.join(&hidden_file), hidden_text).map_err(describe)?;
        run_git(folder, &["add", "--all", "--force"])?;
        run_git(folder, &["commit", "--quiet", "--message", open_text])?;
    }
    run_git(folder, &["push", "--quiet", "origin", "HEAD"])?;
    Ok(())
}

fn check_project_found(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let seen = read_what_agent_saw(world)?;
    for text in [OLD_OPEN_TEXT, NEW_OPEN_TEXT] {
        if !seen.lines().any(|line| line == text) {
            return Err(format!("the agent did not find {text:?}"));
        }
    }
    Ok(())
}

fn check_nothing_hidden_found(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let seen = read_what_agent_saw(world)?;
    for text in [OLD_HIDDEN_TEXT, NEW_HIDDEN_TEXT] {
        if seen.contains(text) {
            return Err(format!("the agent found {text:?}"));
        }
    }
    Ok(())
}

fn check_named_as_allowed(
    _world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 1)?;
    if name != STEP_ALLOWED_HOST {
        return Err(format!("the tasks may not reach {name}"));
    }
    Ok(())
}

fn check_gate_refuses(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 2)?;
    let gate = sandbox_engine(world)?.read_setting(GATE_SETTING);
    let gate = gate.map_err(describe)?;
    let place = gate.trim_start_matches(WEB_ADDRESS_START);
    let mut connection = TcpStream::connect(place).map_err(describe)?;
    let limit = Some(GATE_ANSWER_LIMIT);
    connection.set_read_timeout(limit).map_err(describe)?;
    let request =
        format!("CONNECT {name}:443 HTTP/1.1\r\nHost: {name}\r\n\r\n");
    connection.write_all(request.as_bytes()).map_err(describe)?;
    let mut answer = String::new();
    connection.read_to_string(&mut answer).map_err(describe)?;
    if !answer.starts_with(GATE_REFUSAL) {
        return Err(format!("the way out answered {answer:?}"));
    }
    Ok(())
}

pub const SANDBOX_SECRET_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the project holds the hidden file {string} now and in its \
                  history",
        handler: commit_hidden_file,
    },
    StepDefinition {
        pattern: "the agent of {string} finds the project with its history",
        handler: check_project_found,
    },
    StepDefinition {
        pattern: "it finds nothing that {string} ever held",
        handler: check_nothing_hidden_found,
    },
    StepDefinition {
        pattern: "the task {string} may reach {string}",
        handler: check_named_as_allowed,
    },
    StepDefinition {
        pattern: "the sandbox of {string} cannot reach {string} through \
                  {string}",
        handler: check_gate_refuses,
    },
];
