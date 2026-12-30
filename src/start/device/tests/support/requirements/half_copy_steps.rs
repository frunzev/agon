use std::fs;
use std::path::PathBuf;

use agon_modules::projects::cached_clone_folder;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::folder_contents::read_folder_contents;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::requirements::agent_programs::install_program;
use crate::support::requirements::agent_starts::{
    AgentStart, wait_for_start_under,
};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::runners_steps::{captured, captured_pair};
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::waiting::wait_for;

const COPIES_FOLDER_NAME: &str = "repository-cache";
const NOTE_TEXT: &str = "written by the user";
const GIT_PROGRAM: &str = "git";
const SILENT_SERVER_PROGRAM: &str = "silent-server";
const TRACKED_FILE: &str = "app/README.md";
const BEGINNING_MARK: &str = "git-began";
const GIT_THAT_ASKS_THE_SILENT_SERVER_ONCE: &str = "#!/bin/sh
PATH=\"${PATH#*:}\"
if [ \"$1\" = clone ] && [ ! -e \"$HOME/git-began\" ]; then
  shift
  exec git clone --upload-pack \"${0%/*}/silent-server\" \"$@\"
fi
exec git \"$@\"
";
const GIT_THAT_STOPS_WHILE_FILLING_ONCE: &str = "#!/bin/sh
PATH=\"${PATH#*:}\"
if [ \"$1 $2\" = 'worktree add' ] && [ ! -e \"$HOME/git-began\" ]; then
  shift 2
  git worktree add --no-checkout --lock \"$@\"
  exec \"${0%/*}/silent-server\"
fi
exec git \"$@\"
";
const SILENT_SERVER: &str = "#!/bin/sh
: > \"$HOME/git-began\"
while [ -e \"$0\" ]; do
  sleep 0.1
done
";

fn find_copies_folder(
    world: &mut RunnersWorld,
    runner_name: &str,
) -> Result<PathBuf, String> {
    let runner_data = world.fleet()?.runner_data_folder(runner_name)?;
    Ok(runner_data.join(COPIES_FOLDER_NAME))
}

fn list_other_copies(
    world: &mut RunnersWorld,
    runner_name: &str,
) -> Result<Vec<PathBuf>, String> {
    let copies_folder = find_copies_folder(world, runner_name)?;
    let whole_copy =
        cached_clone_folder(&copies_folder, LOCAL_REPOSITORY_ADDRESS);
    let mut other_copies = Vec::new();
    for entry in fs::read_dir(copies_folder).map_err(describe)? {
        let copy = entry.map_err(describe)?.path();
        if copy != whole_copy {
            other_copies.push(copy);
        }
    }
    Ok(other_copies)
}

fn crash_while_git_works(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    slow_git: &str,
) -> Result<(), String> {
    let (runner_name, title) = captured_pair(captures)?;
    let fleet = world.fleet()?;
    fleet.pair_runner(&runner_name)?;
    let home = fleet.runner(&runner_name)?.home.path().to_path_buf();
    install_program(&home, SILENT_SERVER_PROGRAM, SILENT_SERVER)?;
    install_program(&home, GIT_PROGRAM, slow_git)?;

    world.start_task(&title)?;
    let beginning_mark = home.join(BEGINNING_MARK);
    wait_for(CLAIM_LIMIT, "the git of the app to begin", || {
        Ok(beginning_mark.exists().then_some(()))
    })?;
    world.fleet()?.runner_mut(&runner_name)?.kill();
    Ok(())
}

fn crash_while_copying(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    crash_while_git_works(
        world,
        captures,
        GIT_THAT_ASKS_THE_SILENT_SERVER_ONCE,
    )
}

fn crash_while_filling(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    crash_while_git_works(world, captures, GIT_THAT_STOPS_WHILE_FILLING_ONCE)
}

fn leave_half_copy(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let note_name = captured(captures, 0)?;
    let runner_name = captured(captures, 1)?;
    world.pair_runner(&runner_name)?;

    let copies_folder = find_copies_folder(world, &runner_name)?;
    let half_copy =
        cached_clone_folder(&copies_folder, LOCAL_REPOSITORY_ADDRESS);
    fs::create_dir_all(&half_copy).map_err(describe)?;
    run_git(&half_copy, &["init", "--quiet"])?;
    fs::write(half_copy.join(note_name), NOTE_TEXT).map_err(describe)
}

fn wait_for_agent(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
) -> Result<AgentStart, String> {
    let (runner_name, title) = captured_pair(captures)?;
    let step = world.first_unfinished_step(&title)?;
    let fleet = world.fleet()?;
    let runner_data = fleet.runner_data_folder(&runner_name)?;
    let records = fleet.records_folder();
    wait_for_start_under(records, &step.agent_key, &runner_data)
}

fn check_agent_works(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    wait_for_agent(world, captures).map(|_start| ())
}

fn check_agent_finds_all_files(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let start = wait_for_agent(world, captures)?;
    if !start.folder.join(TRACKED_FILE).exists() {
        return Err(format!("the agent has no {TRACKED_FILE}"));
    }
    Ok(())
}

fn check_only_whole_copy_is_left(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let left_copies = list_other_copies(world, &captured(captures, 0)?)?;
    if !left_copies.is_empty() {
        return Err(format!("{left_copies:?} are still there"));
    }
    Ok(())
}

fn check_note_is_kept(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let note_name = captured(captures, 0)?;
    for copy in list_other_copies(world, &captured(captures, 1)?)? {
        let kept_files = read_folder_contents(&copy).map_err(describe)?;
        let is_kept = kept_files.iter().any(|(path, content)| {
            path.ends_with(&note_name) && content == NOTE_TEXT.as_bytes()
        });
        if is_kept {
            return Ok(());
        }
    }
    Err(format!("{note_name} is gone"))
}

pub const COPY_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: concat!(
            "the app on {string} crashed ",
            "while copying the code of {string}",
        ),
        handler: crash_while_copying,
    },
    StepDefinition {
        pattern: concat!(
            "the app on {string} crashed ",
            "while filling the folder of {string}",
        ),
        handler: crash_while_filling,
    },
    StepDefinition {
        pattern: "an older app left a half copy with {string} on {string}",
        handler: leave_half_copy,
    },
    StepDefinition {
        pattern: "an agent on {string} works on {string}",
        handler: check_agent_works,
    },
    StepDefinition {
        pattern: "the agent on {string} finds all files of {string}",
        handler: check_agent_finds_all_files,
    },
    StepDefinition {
        pattern: "nothing of the cut-off copy is left on {string}",
        handler: check_only_whole_copy_is_left,
    },
    StepDefinition {
        pattern: "{string} of the half copy is still on {string}",
        handler: check_note_is_kept,
    },
];
