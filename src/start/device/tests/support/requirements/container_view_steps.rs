use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use agon_modules::devices::{
    REPOSITORY_CACHE_DIRECTORY_NAME, WORKTREES_DIRECTORY_NAME,
};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::fleet_work::{
    COMMIT_REQUEST_FILE_NAME, let_agent_change_file, release_agent,
};
use crate::support::requirements::protection_steps::fresh_runner_name;
use crate::support::requirements::runner_process::RUNNER_IMAGE;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::requirements::watched_runs::start_run_on;
use crate::support::simulated_engine::{RecordedMount, RecordedRun};

const TASK_FOLDER: &str = "/workspace";
const REPOSITORIES_FOLDER: &str = "/agon/repositories/";
const COVERS_FOLDER: &str = "protected-file-placeholders";
const VOLUME_TARGETS: [&str; 2] = ["/agon/home", "/agon/login"];
const COMMITTED_TEXT: &str = "written in the container";
const COMMITTED_FILE: &str = "from-the-container.md";
const SEEN_RECORD: &str = "seen";
const REQUIRED_OPTIONS: [[&str; 2]; 2] = [
    ["--cap-drop", "ALL"],
    ["--security-opt", "no-new-privileges"],
];
const LOCAL_IMAGE_ONLY: [&str; 2] = ["--pull", "never"];
const EXTRA_RIGHTS: [&str; 9] = [
    "--cap-add",
    "--device",
    "--gpus",
    "--ipc",
    "--pid",
    "--privileged",
    "--userns",
    "--uts",
    "--volume",
];

fn list_agent_runs(world: &SecureWorld) -> Result<Vec<RecordedRun>, String> {
    let engine = world.container_engine.as_ref();
    let engine = engine.ok_or("no runner runs agents in containers")?;
    let mut agent_runs = engine.read_runs().map_err(describe)?;
    agent_runs.retain(|run| {
        run.mounts.iter().any(|mount| mount.target == TASK_FOLDER)
    });
    if agent_runs.is_empty() {
        return Err("no agent ran in a container".to_owned());
    }
    Ok(agent_runs)
}

fn is_part_of_task(mount: &RecordedMount, runner_data: &Path) -> bool {
    let worktrees = runner_data.join(WORKTREES_DIRECTORY_NAME);
    let is_cover = mount.source.starts_with(worktrees.join(COVERS_FOLDER));
    let is_in_repository = mount.target.starts_with(REPOSITORIES_FOLDER);
    match mount.kind.as_str() {
        "tmpfs" => true,
        "volume" => VOLUME_TARGETS.contains(&mount.target.as_str()),
        _ if mount.target == TASK_FOLDER => {
            mount.source.parent() == Some(&worktrees)
        }
        _ if is_in_repository => {
            let clones = runner_data.join(REPOSITORY_CACHE_DIRECTORY_NAME);
            is_cover || mount.source.starts_with(clones)
        }
        _ => is_cover && mount.target.starts_with(TASK_FOLDER),
    }
}

fn check_only_task_folders(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 1)?;
    let runner_data = world.fleet()?.runner_data_folder(&runner_name)?;
    for run in list_agent_runs(world)? {
        for mount in run.mounts {
            if !is_part_of_task(&mount, &runner_data) {
                return Err(format!("the container also got {mount:?}"));
            }
        }
    }
    Ok(())
}

fn find_task_folders(world: &SecureWorld) -> Result<Vec<PathBuf>, String> {
    let mut task_folders = Vec::new();
    for run in list_agent_runs(world)? {
        for mount in run.mounts {
            if mount.target == TASK_FOLDER && mount.source.is_dir() {
                task_folders.push(mount.source);
            }
        }
    }
    Ok(task_folders)
}

fn read_last_commit(repository: &Path) -> Result<String, String> {
    let shown = Command::new("git")
        .arg("-C")
        .arg(repository)
        .args(["log", "-1", "--format=%s"])
        .output()
        .map_err(describe)?;
    Ok(String::from_utf8_lossy(&shown.stdout).trim().to_owned())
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

    let mut last_commits = Vec::new();
    for task_folder in find_task_folders(world)? {
        for entry in fs::read_dir(task_folder).map_err(describe)? {
            let repository = entry.map_err(describe)?.path();
            last_commits.push(read_last_commit(&repository)?);
        }
    }
    release_agent(world.fleet()?, &step.agent_key)?;
    if last_commits.iter().any(|message| message == COMMITTED_TEXT) {
        return Ok(());
    }
    Err(format!("the last commits are {last_commits:?}"))
}

fn check_nothing_named(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let runner_name = captured(captures, 0)?;
    let probe = world.sandbox_probe.as_ref();
    let agent_key = probe.ok_or("no task ran")?.step.agent_key.clone();
    let fleet = world.fleet()?;
    let runner = fleet.runner(&runner_name)?;
    let folders = [
        runner.data.path().to_path_buf(),
        runner.home.path().to_path_buf(),
        fleet.origin_folder(""),
    ];

    let starts = read_agent_starts(fleet.records_folder(), &agent_key)?;
    let start = starts.first().ok_or("no agent was started")?;
    let seen_file = fleet
        .records_folder()
        .join(&agent_key)
        .join("starts")
        .join(&start.process_id)
        .with_extension(SEEN_RECORD);
    let seen = fs::read(seen_file).map_err(describe)?;
    let seen = String::from_utf8_lossy(&seen);
    if !seen.contains(REPOSITORIES_FOLDER) {
        return Err("the agent did not look around".to_owned());
    }
    for folder in folders {
        let folder_name = folder.display().to_string();
        let shown = seen
            .lines()
            .find(|line| line.contains(folder_name.trim_end_matches('/')));
        if let Some(line) = shown {
            return Err(format!("the container shows {line:?}"));
        }
    }
    Ok(())
}

fn has_pair(options: &[String], pair: [&str; 2]) -> bool {
    options.windows(pair.len()).any(|window| window == pair)
}

fn check_no_extra_right(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for run in list_agent_runs(world)? {
        for pair in REQUIRED_OPTIONS {
            if !has_pair(&run.options, pair) {
                return Err(format!("{pair:?} is missing"));
            }
        }
        let extra_right = run.options.iter().find(|option| {
            let name = option.split('=').next().unwrap_or_default();
            EXTRA_RIGHTS.contains(&name)
        });
        if let Some(extra_right) = extra_right {
            return Err(format!("the container got {extra_right}"));
        }
    }
    Ok(())
}

fn check_own_image(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    for run in list_agent_runs(world)? {
        let is_own_image =
            run.options.iter().any(|option| option == RUNNER_IMAGE);
        if !is_own_image || !has_pair(&run.options, LOCAL_IMAGE_ONLY) {
            return Err("the container came from another image".to_owned());
        }
    }
    Ok(())
}

pub const CONTAINER_VIEW_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "the container of {string} gets no other folder of {string}",
        handler: check_only_task_folders,
    },
    StepDefinition {
        pattern: "the agent of {string} can still commit its work",
        handler: check_commit,
    },
    StepDefinition {
        pattern: "no file, variable or folder name in the container names a \
                  folder of {string}",
        handler: check_nothing_named,
    },
    StepDefinition {
        pattern: "the container of {string} runs without any extra right",
        handler: check_no_extra_right,
    },
    StepDefinition {
        pattern: "the container of {string} comes only from the image built \
                  on {string}",
        handler: check_own_image,
    },
];
