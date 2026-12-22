use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use orchestration_hub::clone_locks::CloneLocks;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::worktree_plan::{RepositoryWorktreePlan, WorktreePlan};
use orchestration_hub::worktrees::{
    WorktreeError, delete_task_branches, remove_worktrees,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};

const SHELL_PROGRAM: &str = "sh";
const SHELL_SCRIPT_FLAG: &str = "-c";
const RECORD_SCRIPT: &str = "printf '%s\\n' \"$2\" >> \"$1\"; exit \"$3\"";
const SUCCEEDED_CODE: i32 = 0;
const FAILED_CODE: i32 = 1;
const GIT_FOLDER_NAME: &str = ".git";
const LOG_FILE_NAME: &str = "git-calls.log";
const TASK_FOLDER_NAME: &str = "task";
const BRANCH_NAME: &str = "task/round";
const MOST_REPOSITORIES: usize = 5;
const ROUND_CASES: u32 = 16;

fn record_command(
    log: &Path,
    repository_name: &str,
    exit_code: i32,
) -> CommandSpecification {
    let arguments = [
        SHELL_SCRIPT_FLAG,
        RECORD_SCRIPT,
        SHELL_PROGRAM,
        &log.display().to_string(),
        repository_name,
        &exit_code.to_string(),
    ];
    CommandSpecification {
        program: SHELL_PROGRAM.to_owned(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}

fn plan_repository(
    root: &Path,
    index: usize,
    exit_code: i32,
) -> RepositoryWorktreePlan {
    let repository_name = format!("repository-{index}");
    let log = root.join(LOG_FILE_NAME);
    let command = record_command(&log, &repository_name, exit_code);
    RepositoryWorktreePlan {
        address: repository_name.clone(),
        cached_clone: root.join(format!("{repository_name}-clone")),
        worktree: root.join(&repository_name),
        clone_command: command.clone(),
        fetch_command: command.clone(),
        add_worktree_command: command.clone(),
        add_kept_branch_worktree_command: command.clone(),
        remove_worktree_command: command.clone(),
        delete_branch_command: command,
    }
}

fn plan_rounds(root: &Path, exit_codes: &[i32]) -> WorktreePlan {
    let mut repositories = Vec::new();
    for (index, exit_code) in exit_codes.iter().enumerate() {
        repositories.push(plan_repository(root, index, *exit_code));
    }
    WorktreePlan {
        task_folder: root.join(TASK_FOLDER_NAME),
        branch: BRANCH_NAME.to_owned(),
        repositories,
    }
}

fn read_called_repositories(
    root: &Path,
) -> Result<Vec<String>, TestCaseError> {
    let log = root.join(LOG_FILE_NAME);
    if !log.exists() {
        return Ok(Vec::new());
    }
    let logged =
        fs::read_to_string(log).map_err(|problem| fail_with(&problem))?;
    Ok(logged.lines().map(str::to_owned).collect())
}

fn list_repository_names(plan: &WorktreePlan) -> Vec<String> {
    let mut names = Vec::new();
    for repository in &plan.repositories {
        names.push(repository.address.clone());
    }
    names
}

fn check_out(worktree: &Path) -> Result<PathBuf, TestCaseError> {
    let git_folder = worktree.join(GIT_FOLDER_NAME);
    fs::create_dir_all(&git_folder).map_err(|problem| fail_with(&problem))?;
    Ok(git_folder)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ROUND_CASES))]

    #[test]
    fn test_run_git_for_each_repository_property_visits_every_one_in_order(
        repository_count in 1..=MOST_REPOSITORIES,
    ) {
        let folder = create_target_folder()?;
        let exit_codes = vec![SUCCEEDED_CODE; repository_count];
        let plan = plan_rounds(folder.path(), &exit_codes);

        delete_task_branches(&plan, &CloneLocks::default())
            .map_err(|problem| fail_with(&problem))?;

        let called = read_called_repositories(folder.path())?;
        prop_assert_eq!(called, list_repository_names(&plan));
    }

    #[test]
    fn test_run_git_for_each_repository_property_stops_at_the_first_failure(
        repository_count in 1..=MOST_REPOSITORIES,
        failing_choice in any::<prop::sample::Index>(),
    ) {
        let folder = create_target_folder()?;
        let failing_index = failing_choice.index(repository_count);
        let mut exit_codes = vec![SUCCEEDED_CODE; repository_count];
        exit_codes[failing_index] = FAILED_CODE;
        let plan = plan_rounds(folder.path(), &exit_codes);

        let deleted = delete_task_branches(&plan, &CloneLocks::default());

        let is_git_failure =
            matches!(deleted, Err(WorktreeError::GitFailed { .. }));
        prop_assert!(is_git_failure, "{:?}", deleted);
        let called = read_called_repositories(folder.path())?;
        let names = list_repository_names(&plan);
        prop_assert_eq!(called, names[..=failing_index].to_vec());
    }

    #[test]
    fn test_remove_checked_out_worktree_property_skips_plain_folders(
        checkouts in vec(any::<bool>(), 1..=MOST_REPOSITORIES),
    ) {
        let folder = create_target_folder()?;
        let exit_codes = vec![SUCCEEDED_CODE; checkouts.len()];
        let plan = plan_rounds(folder.path(), &exit_codes);
        let mut checked_out_names = Vec::new();
        for (repository, is_checked_out) in
            plan.repositories.iter().zip(&checkouts)
        {
            if *is_checked_out {
                check_out(&repository.worktree)?;
                checked_out_names.push(repository.address.clone());
            }
        }

        remove_worktrees(&plan, &CloneLocks::default())
            .map_err(|problem| fail_with(&problem))?;

        let called = read_called_repositories(folder.path())?;
        prop_assert_eq!(called, checked_out_names);
    }
}
