use agon_modules::agents::PROJECT_FOLDER_OPTION;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::requirements::agent_starts::read_agent_starts;
use crate::support::requirements::link_steps::require_name;
use crate::support::requirements::project_files_world::MAIN_BRANCH;
use crate::support::requirements::project_folder_steps::commit_files;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::task_agents::{
    PROJECT_NAME, find_repository_folder,
};
use crate::support::requirements::task_window_world::TaskWindowWorld;

const COMMANDS_FOLDER: &str = ".claude/commands";
const COMMAND_TEXT: &str = "Publish the next version";

fn locate_command_file(command: &str) -> String {
    let command_name = command.trim_start_matches('/');
    format!("{COMMANDS_FOLDER}/{command_name}.md")
}

fn define_project_command(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    require_name(&captured(captures, 0)?, PROJECT_NAME)?;
    let command_file = locate_command_file(&captured(captures, 1)?);
    let origin = world
        .agents
        .fleet()?
        .origin_folder(LOCAL_REPOSITORY_ADDRESS);
    let origin_text = origin.display().to_string();
    let copy = TempDir::new().map_err(describe)?;
    run_git(copy.path(), &["clone", "--quiet", &origin_text, "."])?;
    commit_files(copy.path(), &[(&command_file, COMMAND_TEXT)])?;
    run_git(copy.path(), &["push", "--quiet", "origin", MAIN_BRANCH])?;
    Ok(())
}

fn check_project_command_ran(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    table: &DataTable,
) -> Result<(), String> {
    check_own_command_ran(world, captures, table)?;
    let command_file = locate_command_file(&captured(captures, 0)?);
    let agent = world.agents.agent(&world.last_title()?)?;
    let project_folder = find_repository_folder(&agent.folder)?;
    let command_path = agent.folder.join(&project_folder).join(command_file);
    if !command_path.is_file() {
        return Err(format!("{} is missing", command_path.display()));
    }

    let option = format!("{PROJECT_FOLDER_OPTION}{project_folder}");
    let records = world.agents.fleet()?.records_folder();
    for start in read_agent_starts(records, &agent.key)? {
        if !start.arguments.contains(&option) {
            return Err(format!("Claude started with {:?}", start.arguments));
        }
    }
    Ok(())
}

fn start_agent_of_kind(
    world: &mut TaskWindowWorld,
    title: &str,
    kind: &str,
    program: &str,
) -> Result<(), String> {
    world.agents.agent_kind = Some(kind.to_owned());
    world.program = Some(program.to_owned());
    world.start_working_agent(title)
}

fn start_claude_code(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    start_agent_of_kind(world, &title, "claude_code", "claude")
}

fn start_codex(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    start_agent_of_kind(world, &title, "codex", "codex")
}

fn start_gemini(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = captured(captures, 0)?;
    start_agent_of_kind(world, &title, "gemini_cli", "gemini")
}

fn check_own_command_ran(
    world: &mut TaskWindowWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let command = captured(captures, 0)?;
    world.slash_command = Some(command.clone());
    let expected = json!({ "message": command });
    world.agents.wait_until_heard(&title, &expected)?;
    let program = world.program.clone().ok_or("no agent was chosen")?;
    let started_programs = world.list_started_programs()?;
    let is_only_program =
        started_programs.iter().all(|started| started == &program);
    if !is_only_program {
        return Err(format!("the programs {started_programs:?} ran"));
    }
    Ok(())
}

fn check_command_answer_shows(
    world: &mut TaskWindowWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let title = world.last_title()?;
    let command = world.slash_command.clone().ok_or("no command ran")?;
    let answer = format!("ran {command}");
    world.agents.wait_for_agent_text(&title, &answer)
}

pub const SLASH_COMMAND_STEPS: &[StepDefinition<TaskWindowWorld>] = &[
    StepDefinition {
        pattern: "the agent of {string} is Claude Code",
        handler: start_claude_code,
    },
    StepDefinition {
        pattern: "the agent of {string} is Codex",
        handler: start_codex,
    },
    StepDefinition {
        pattern: "the agent of {string} is Gemini CLI",
        handler: start_gemini,
    },
    StepDefinition {
        pattern: "the project {string} defines the Claude Code command {string}",
        handler: define_project_command,
    },
    StepDefinition {
        pattern: "Claude Code runs the project's {string} command",
        handler: check_project_command_ran,
    },
    StepDefinition {
        pattern: "Claude Code runs its own {string} command",
        handler: check_own_command_ran,
    },
    StepDefinition {
        pattern: "Codex runs its own {string} command",
        handler: check_own_command_ran,
    },
    StepDefinition {
        pattern: "Gemini CLI runs its own {string} command",
        handler: check_own_command_ran,
    },
    StepDefinition {
        pattern: "the chat shows its answer",
        handler: check_command_answer_shows,
    },
];
