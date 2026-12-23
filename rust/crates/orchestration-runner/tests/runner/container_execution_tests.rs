use std::fs;

use orchestration_core::agent_place::AgentPlace;
use orchestration_core::device::SandboxKind;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_hub::protected_file_covers::PLACEHOLDER_FOLDER_NAME;
use orchestration_hub::workspace_mounts::CONTAINER_WORKSPACE_DIRECTORY;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;

use crate::claude_runs::ClaudeScenario;
use crate::support::{TestResult, to_case_error};

const CONTAINER_CASES: u32 = 4;
const CONTAINER_ARGUMENTS_FILE: &str = "container.txt";
const PROTECTED_PATTERN: &str = "*.secret";
const HIDING_REASON_START: &str = "could not hide the files agents can't read";

fn prepare_container_scenario(
    secret_file: &str,
    shared_file: &str,
) -> TestResult<ClaudeScenario> {
    let files = [(secret_file, "secret"), (shared_file, "shared")];
    let mut scenario = ClaudeScenario::in_repository("look-around", &files)?;
    for sandbox in &mut scenario.configuration.sandboxes {
        sandbox.kind = SandboxKind::Container;
    }
    scenario.assignment.task.agent_place = Some(AgentPlace::Container);
    scenario.assignment.protected_files = ProtectedFiles {
        patterns: vec![PROTECTED_PATTERN.to_owned()],
    };
    Ok(scenario)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CONTAINER_CASES))]

    #[test]
    fn test_execute_property_a_container_covers_only_the_protected_files(
        secret_file in "[a-z]{1,8}\\.secret",
        shared_file in "[a-z]{1,8}\\.txt",
    ) {
        let scenario = prepare_container_scenario(&secret_file, &shared_file)
            .map_err(to_case_error)?;

        let run = scenario.run_quietly().map_err(to_case_error)?;

        let arguments_path =
            scenario.folders.records.join(CONTAINER_ARGUMENTS_FILE);
        let arguments = fs::read_to_string(arguments_path)?;
        let covers: Vec<&str> = arguments
            .lines()
            .filter(|argument| argument.contains(PLACEHOLDER_FOLDER_NAME))
            .collect();
        let covered_file =
            format!("{CONTAINER_WORKSPACE_DIRECTORY}/app/{secret_file}");
        let covered_target = format!("target={covered_file},");
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(covers.len(), 1);
        prop_assert!(covers[0].contains(&covered_target), "{covers:?}");
    }

    #[test]
    fn test_execute_property_files_that_stay_visible_never_meet_the_agent(
        secret_file in "[a-z]{1,8}\\.secret",
        shared_file in "[a-z]{1,8}\\.txt",
    ) {
        let scenario = prepare_container_scenario(&secret_file, &shared_file)
            .map_err(to_case_error)?;
        let worktrees_root = &scenario.folders.worktrees_root;
        fs::create_dir_all(worktrees_root)?;
        fs::write(worktrees_root.join(PLACEHOLDER_FOLDER_NAME), "taken")?;

        let reason = scenario.check_run_fails_before_agent_starts()?;

        prop_assert!(reason.starts_with(HIDING_REASON_START));
    }
}
