use std::env;
use std::path::{Path, PathBuf};

use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use crate::run_agent::device::local_process_guard_properties::guarded_folders::{
    GuardedFolders, prepare_folders, to_case_error, write_program,
};
use crate::support::restricted_rerun::{is_restricted, rerun_restricted};
use crate::support::scarce_resource_tests::TestResult;

const GUARD_CASES: u32 = 6;
const ENVIRONMENT_PROGRAM: &str = "/usr/bin/env";
const SEARCH_PATH: &str = "PATH";
const AGENTS: [AgentPlaces; 3] = [
    AgentPlaces {
        program: "claude",
        own_folder: ".claude",
        settings: ".claude/settings.json",
    },
    AgentPlaces {
        program: "codex",
        own_folder: ".codex",
        settings: ".codex/config.toml",
    },
    AgentPlaces {
        program: "gemini",
        own_folder: ".gemini",
        settings: ".gemini/settings.json",
    },
];

#[derive(Clone, Copy, Debug)]
struct AgentPlaces {
    program: &'static str,
    own_folder: &'static str,
    settings: &'static str,
}

fn read_tools_folder() -> Result<PathBuf, TestCaseError> {
    let search_path = env::var_os(SEARCH_PATH).unwrap_or_default();
    env::split_paths(&search_path)
        .next()
        .ok_or_else(|| to_case_error("the search path is empty"))
}

fn check_agent_places(
    folders: &GuardedFolders,
    agent: AgentPlaces,
    inside: &str,
) -> Result<(), TestCaseError> {
    let home = &folders.guard.home;
    let guarded = folders.guard_program(agent.program)?;

    let own_file = home.join(agent.own_folder).join(inside);
    prop_assert!(guarded.can_read(&own_file));
    prop_assert!(guarded.can_change(&own_file));
    let settings = home.join(agent.settings);
    prop_assert!(guarded.can_read(&settings));
    prop_assert!(!guarded.can_change(&settings));
    for other_agent in AGENTS {
        if other_agent.program != agent.program {
            let other_file = home.join(other_agent.own_folder).join(inside);
            prop_assert!(!guarded.can_read(&other_file));
            prop_assert!(!guarded.can_change(&other_file));
        }
    }
    let account_copy = home.join(format!(".claude.json.{inside}"));
    let is_claude = agent.program == "claude";
    prop_assert_eq!(guarded.can_change(&account_copy), is_claude);
    let git_settings = home.join(".gitconfig");
    prop_assert!(guarded.can_read(&git_settings));
    prop_assert!(!guarded.can_change(&git_settings));
    prop_assert!(!guarded.can_read(&home.join(".ssh").join(inside)));
    Ok(())
}

fn check_listed_tools(
    folders: &mut GuardedFolders,
    tools_folder: &Path,
    program: &str,
) -> Result<(), TestCaseError> {
    let home = tools_folder
        .ancestors()
        .nth(2)
        .ok_or_else(|| to_case_error("the tools are outside a home"))?;
    folders.guard.home = home.to_path_buf();

    let guarded = folders.guard_program(program)?;

    let program_path = tools_folder.join(program);
    let library = tools_folder.with_file_name("lib").join(program);
    for tool_file in [&program_path, &library] {
        prop_assert!(guarded.can_read(tool_file));
        prop_assert!(!guarded.can_change(tool_file));
    }
    prop_assert!(!guarded.can_read(&home.join(program)));
    prop_assert!(!guarded.can_read(&home.join("notes").join(program)));
    Ok(())
}

pub fn rerun_with_agents(test_name: &str) -> TestResult {
    let temporary = tempfile::tempdir()?;
    let root = temporary.path().canonicalize()?;
    let tools_folder = root.join("home/.tools/bin");
    for agent in AGENTS {
        write_program(&tools_folder, agent.program)?;
    }
    let folders = [tools_folder, root, PathBuf::from("relative-tools")];
    let search_path = env::join_paths(folders)?;
    let assignment = format!("{SEARCH_PATH}={}", search_path.display());
    rerun_restricted(ENVIRONMENT_PROGRAM, &[&assignment], test_name)
}

#[test]
fn test_find_agent_home_files_property_agents_change_only_their_own()
-> TestResult {
    if !is_restricted() {
        return rerun_with_agents(
            "run_agent::device::\
             local_process_guard_properties::\
             agent_file_properties::\
             test_find_agent_home_files_property_\
             agents_change_only_their_own",
        );
    }
    let cases = (prop::sample::select(AGENTS.to_vec()), "[a-z]{1,12}-own");
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&cases, |(agent, inside)| {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        check_agent_places(&folders, agent, &inside)
    })?;
    Ok(())
}

#[test]
fn test_list_readable_tools_property_listed_tools_open_nothing_else()
-> TestResult {
    if !is_restricted() {
        return rerun_with_agents(
            "run_agent::device::\
             local_process_guard_properties::\
             agent_file_properties::\
             test_list_readable_tools_property_\
             listed_tools_open_nothing_else",
        );
    }
    let cases = prop::sample::select(AGENTS.to_vec());
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&cases, |agent| {
        let mut folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let tools_folder = read_tools_folder()?;
        check_listed_tools(&mut folders, &tools_folder, agent.program)
    })?;
    Ok(())
}

#[test]
fn test_list_program_folders_property_works_without_a_search_path()
-> TestResult {
    if !is_restricted() {
        return rerun_restricted(
            ENVIRONMENT_PROGRAM,
            &["-u", SEARCH_PATH],
            "run_agent::device::\
             local_process_guard_properties::\
             agent_file_properties::\
             test_list_program_folders_property_\
             works_without_a_search_path",
        );
    }
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&"[a-z]{12}-missing", |missing_program| {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let program = folders.program.display().to_string();
        let guarded = folders.guard_program(&program)?;
        prop_assert!(!guarded.can_read(&folders.guard.home));
        prop_assert!(folders.guard_program(&missing_program).is_err());
        Ok(())
    })?;
    Ok(())
}
