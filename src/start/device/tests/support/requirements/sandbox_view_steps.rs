use std::fs;
use std::path::{Path, PathBuf};

use agon_modules::devices::{
    REPOSITORY_CACHE_DIRECTORY_NAME, WORKTREES_DIRECTORY_NAME,
};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::git_origin::run_git;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, COMMIT_REQUEST_FILE_NAME, let_agent_change_file,
    release_agent,
};
use crate::support::requirements::protection_steps::fresh_runner_name;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::sandbox_limit_steps::{
    list_task_sandboxes, sandbox_engine,
};
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::requirements::watched_runs::start_run_on;
use crate::support::simulated_engine::PREPARED_IMAGE;
use crate::support::waiting::wait_for;

const WORKSPACE_IN_SANDBOX: &str = "/home/agent/workspace";
const COMMITTED_TEXT: &str = "written in the sandbox";
const COMMITTED_FILE: &str = "from-the-sandbox.md";
const SEEN_RECORD: &str = "seen";
const NEUTRAL_ZONE: &str = "TZ=UTC";
const KNOWN_OPTIONS: [&str; 10] = [
    "--name",
    "--template",
    "--pull",
    "--cpus",
    "--memory",
    "--skills",
    "--static-mcp",
    "--no-progress",
    "--env",
    "--deny-network",
];
const SAME_SIZE_EVERYWHERE: [(&str, &str); 2] =
    [("--cpus", "2"), ("--memory", "4g")];
const PREPARED_HERE: [(&str, &str); 2] =
    [("--template", PREPARED_IMAGE), ("--pull", "never")];
const NO_LENT_PROGRAMS: [(&str, &str); 2] =
    [("--skills", "off"), ("--static-mcp", "none")];
const NOT_LENT: [(&str, &str); 9] = [
    ("ssh.agentForwardingEnabled", "false"),
    ("clipboard.imagePaste", "false"),
    ("clipboard.textCopy", "false"),
    ("clipboard.textPaste", "false"),
    ("browser.enabled", "false"),
    ("claude.chrome", "false"),
    ("claude.remoteControl", "false"),
    ("mounts.allowSensitiveState", "false"),
    ("skills.defaultMode", "off"),
];

fn check_no_shared_folder(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for sandbox in list_task_sandboxes(world)? {
        for option in &sandbox.options {
            let is_unknown_option = option.starts_with('-')
                && !KNOWN_OPTIONS.contains(&option.as_str());
            if is_unknown_option || Path::new(option).exists() {
                return Err(format!("the sandbox also got {option}"));
            }
        }
    }
    Ok(())
}

fn list_repositories(folder: &Path) -> Result<Vec<PathBuf>, String> {
    let mut repositories = Vec::new();
    for entry in fs::read_dir(folder).map_err(describe)? {
        let path = entry.map_err(describe)?.path();
        if path.join("HEAD").is_file() {
            repositories.push(path);
        } else if path.is_dir() {
            repositories.extend(list_repositories(&path)?);
        }
    }
    Ok(repositories)
}

fn holds_commit(clones: &Path) -> Result<bool, String> {
    let words = ["log", "--all", "--format=%B", "--", COMMITTED_FILE];
    for repository in list_repositories(clones)? {
        if !run_git(&repository, &words)?.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

fn check_commit(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    let runner_name = fresh_runner_name(world)?;
    let step = world.plan_step();
    let fleet = world.fleet()?;
    start_run_on(fleet, &runner_name, &title, step.clone())?;
    let change = (COMMITTED_FILE, COMMITTED_TEXT);
    let request = COMMIT_REQUEST_FILE_NAME;
    let_agent_change_file(fleet, &step.agent_key, request, change)?;
    release_agent(fleet, &step.agent_key)?;

    let runner_data = fleet.runner_data_folder(&runner_name)?;
    let clones = runner_data.join(REPOSITORY_CACHE_DIRECTORY_NAME);
    wait_for(CLAIM_LIMIT, "the commit to come back", || {
        Ok(holds_commit(&clones)?.then_some(()))
    })
}

pub fn read_what_agent_saw(world: &mut SecureWorld) -> Result<String, String> {
    let probe = world.sandbox_probe.as_ref();
    let agent_key = probe.ok_or("no task ran")?.step.agent_key.clone();
    let records = world.fleet()?.records_folder();
    let starts = read_agent_starts(records, &agent_key)?;
    let start = starts.first().ok_or("no agent was started")?;
    let seen_file = records
        .join(&agent_key)
        .join("starts")
        .join(&start.process_id)
        .with_extension(SEEN_RECORD);
    let seen = fs::read(seen_file).map_err(describe)?;
    let seen = String::from_utf8_lossy(&seen).into_owned();
    if !seen.contains(WORKSPACE_IN_SANDBOX) {
        return Err("the agent did not look around".to_owned());
    }
    Ok(seen)
}

fn check_nothing_named(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let seen = read_what_agent_saw(world)?;
    let fleet = world.fleet()?;
    let runner = fleet.runner(&runner_name)?;
    let folders = [
        runner.data.path().to_path_buf(),
        runner.home.path().to_path_buf(),
        fleet.origin_folder(""),
        PathBuf::from(WORKTREES_DIRECTORY_NAME),
    ];
    for folder in folders {
        let folder_name = folder.display().to_string();
        let shown = seen
            .lines()
            .find(|line| line.contains(folder_name.trim_end_matches('/')));
        if let Some(line) = shown {
            return Err(format!("the sandbox shows {line:?}"));
        }
    }
    Ok(())
}

fn check_nothing_told_about_it(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let seen = read_what_agent_saw(world)?;
    if !seen.lines().any(|line| line == NEUTRAL_ZONE) {
        return Err("the sandbox shows another time zone".to_owned());
    }
    check_options(world, &SAME_SIZE_EVERYWHERE)
}

fn check_options(
    world: &SecureWorld,
    expected: &[(&str, &str)],
) -> Result<(), String> {
    for sandbox in list_task_sandboxes(world)? {
        for (name, value) in expected {
            if !sandbox.has_pair(name, value) {
                return Err(format!("{name} {value} is missing"));
            }
        }
    }
    Ok(())
}

fn check_nothing_lent(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let engine = sandbox_engine(world)?;
    for (key, expected) in NOT_LENT {
        let value = engine.read_setting(key).map_err(describe)?;
        if value != expected {
            return Err(format!("{key} is {value}"));
        }
    }
    check_options(world, &NO_LENT_PROGRAMS)
}

fn check_prepared_here(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    check_options(world, &PREPARED_HERE)
}

pub const SANDBOX_VIEW_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the sandbox of {string} shares no folder of {string}",
        handler: check_no_shared_folder,
    },
    StepDefinition {
        pattern: "the agent of {string} can still commit its work",
        handler: check_commit,
    },
    StepDefinition {
        pattern: "no file, variable or folder name in the sandbox names a \
                  folder of {string}",
        handler: check_nothing_named,
    },
    StepDefinition {
        pattern: "the sandbox shows neither the time zone nor the size of \
                  {string}",
        handler: check_nothing_told_about_it,
    },
    StepDefinition {
        pattern: "the sandbox of {string} gets no SSH key, clipboard, \
                  browser, skill or tool of {string}",
        handler: check_nothing_lent,
    },
    StepDefinition {
        pattern: "the sandbox of {string} comes only from the one prepared \
                  on {string}",
        handler: check_prepared_here,
    },
];
