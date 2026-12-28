use std::fs;
use std::path::Path;

use orchestration_runner::agents_file::AGENTS_FILE_NAME;
use orchestration_runner::branch_fetching::BranchFetchProblem;
use orchestration_runner::newer_commits::{
    NewerCommits, NewerCommitsProblem, compose_newer_commits_section,
    describe_missed_commits,
};
use orchestration_runner::working_steps::WorkingSteps;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::subsequence;

use crate::git_support::{commit_empty, run_git};
use crate::shared_tasks::{SharedTask, TaskCopy, write_files};
use crate::support::{TestResult, to_case_error};
use crate::working_steps_tests::enter_steps;

const GIT_CASES: u32 = 8;
const MOST_WORKING_STEPS: usize = 2;
const HERE: usize = 0;
const ELSEWHERE: usize = 1;
const TASK_TITLE: &str = "shared-work";
const START_FILES: [(&str, &str); 3] = [
    ("first.txt", "start"),
    ("second.txt", "start"),
    (".gitignore", "*.log"),
];
const IGNORED_FILE: &str = "built.log";
const CHANGED_FILES: [&str; 4] =
    ["first.txt", "second.txt", "new.txt", IGNORED_FILE];
const OPEN_TEXT: &str = "open";
const PUSHED_TEXT: &str = "pushed";

fn push_files_elsewhere(
    task: &SharedTask,
    file_names: &[&str],
) -> TestResult<()> {
    if file_names.is_empty() {
        return Ok(());
    }
    let elsewhere = task.prepare_on(ELSEWHERE)?;
    elsewhere.commit_files(file_names, PUSHED_TEXT)?;
    elsewhere.push()
}

fn prepare_beside_pushed(
    pushed_files: &[&str],
) -> TestResult<(SharedTask, TaskCopy)> {
    let task = SharedTask::titled(TASK_TITLE, &START_FILES)?;
    let kept = task.prepare_on(HERE)?;
    push_files_elsewhere(&task, pushed_files)?;
    Ok((task, kept))
}

fn check_files_hold(
    folder: &Path,
    file_names: &[&str],
    expected_text: &str,
) -> Result<(), TestCaseError> {
    for file_name in file_names {
        let text = fs::read_to_string(folder.join(file_name))?;
        prop_assert_eq!(text, expected_text);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_take_newer_commits_property_open_work_is_never_touched(
        pushed_files in subsequence(CHANGED_FILES.to_vec(), 0..=4),
        open_files in subsequence(CHANGED_FILES.to_vec(), 0..=4),
    ) {
        let (_task, kept) =
            prepare_beside_pushed(&pushed_files).map_err(to_case_error)?;
        let folder = &kept.worktree.folder;
        write_files(folder, &open_files, OPEN_TEXT).map_err(to_case_error)?;

        let nobody = WorkingSteps::default();
        let catching_up = kept.catch_up(&nobody).map_err(to_case_error)?;

        let has_push = !pushed_files.is_empty();
        let is_in_the_way =
            open_files.iter().any(|name| pushed_files.contains(name));
        let is_moved = has_push && !is_in_the_way;
        let has_old_changes =
            open_files.iter().any(|name| *name != IGNORED_FILE);
        let is_as_expected = match &catching_up {
            Ok(NewerCommits::NoneFound) => !has_push,
            Ok(NewerCommits::Taken) => is_moved && !has_old_changes,
            Err(NewerCommitsProblem::TakenUnderOldChanges) => {
                is_moved && has_old_changes
            }
            Err(NewerCommitsProblem::Git(_)) => is_in_the_way,
            Err(_) => false,
        };
        prop_assert!(is_as_expected, "{:?}", catching_up);
        check_files_hold(folder, &open_files, OPEN_TEXT)?;
        if is_moved {
            check_files_hold(folder, &pushed_files, PUSHED_TEXT)?;
        }
    }

    #[test]
    fn test_take_newer_commits_property_only_work_counts_as_an_old_change(
        pushed_files in subsequence(CHANGED_FILES.to_vec(), 1..=4),
        nested_repository in "[a-z]{1,9}",
        rules in "[a-z]{1,9}",
    ) {
        let (_task, kept) =
            prepare_beside_pushed(&pushed_files).map_err(to_case_error)?;
        let folder = &kept.worktree.folder;
        fs::write(folder.join(AGENTS_FILE_NAME), rules)?;
        let nested_folder = folder.join(nested_repository);
        fs::create_dir(&nested_folder)?;
        run_git(&nested_folder, &["init", "--quiet"])
            .map_err(to_case_error)?;
        commit_empty(&nested_folder, "Inside").map_err(to_case_error)?;

        let nobody = WorkingSteps::default();
        let catching_up = kept.catch_up(&nobody).map_err(to_case_error)?;

        let is_taken = matches!(catching_up, Ok(NewerCommits::Taken));
        prop_assert!(is_taken, "{:?}", catching_up);
    }

    #[test]
    fn test_take_newer_commits_property_a_folder_in_use_stays_as_it_is(
        pushed_files in subsequence(CHANGED_FILES.to_vec(), 1..=4),
        step_count in 1..=MOST_WORKING_STEPS,
    ) {
        let task = SharedTask::titled(TASK_TITLE, &START_FILES)
            .map_err(to_case_error)?;
        let kept = task.prepare_on(HERE).map_err(to_case_error)?;
        let commit = kept.read_commit().map_err(to_case_error)?;
        push_files_elsewhere(&task, &pushed_files).map_err(to_case_error)?;

        let steps_in_folder = enter_steps(step_count);
        let catching_up =
            kept.catch_up(&steps_in_folder).map_err(to_case_error)?;

        let is_left_alone =
            matches!(catching_up, Err(NewerCommitsProblem::FolderInUse));
        prop_assert!(is_left_alone, "{:?}", catching_up);
        let kept_commit = kept.read_commit().map_err(to_case_error)?;
        prop_assert_eq!(kept_commit, commit);
    }
}

proptest! {
    #[test]
    fn test_describe_missed_commits_property_one_line_says_what_and_why(
        branch in "task/[a-z-]{1,20}",
        address in "https://github\\.com/[a-z]{1,9}/[a-z]{1,9}",
        reason in "[a-z]{1,9}",
        further_lines in vec("[a-z]{0,9}", 0..3),
    ) {
        let output = format!("{reason}\n{}", further_lines.join("\n"));
        let failed_look = BranchFetchProblem::Failed(output);

        let not_fetched = describe_missed_commits(
            &branch,
            &address,
            &NewerCommitsProblem::NotFetched(failed_look),
        );
        let left_out = describe_missed_commits(
            &branch,
            &address,
            &NewerCommitsProblem::FolderInUse,
        );

        let taken_under_changes = describe_missed_commits(
            &branch,
            &address,
            &NewerCommitsProblem::TakenUnderOldChanges,
        );

        prop_assert_eq!(taken_under_changes, format!(
            "This step took the newest commits of {branch} in {address}: \
             the folder still holds older changes that were never pushed"
        ));
        prop_assert_eq!(not_fetched, format!(
            "This step could not look for newer commits of {branch} in \
             {address}: git fetch failed: {reason}"
        ));
        prop_assert_eq!(left_out, format!(
            "This step works without the newest commits of {branch} in \
             {address}: another step is still working in the same folder"
        ));
    }

    #[test]
    fn test_compose_newer_commits_section_property_only_a_lone_agent_merges(
        branch in "task/[a-z-]{1,20}",
        folder in "[a-z]{1,9}",
    ) {
        let failed_look = BranchFetchProblem::Failed(String::new());
        let problems = [
            (NewerCommitsProblem::OwnCommits, true, true),
            (NewerCommitsProblem::TakenUnderOldChanges, false, true),
            (NewerCommitsProblem::FolderInUse, false, false),
            (NewerCommitsProblem::NotFetched(failed_look), false, false),
        ];

        for (problem, has_to_merge, has_to_look) in problems {
            let section =
                compose_newer_commits_section(&branch, &folder, &problem);

            prop_assert!(section.starts_with("## Newer commits\n"));
            let folder_line = format!("{folder}/ ");
            prop_assert!(section.contains(&folder_line));
            let merge_request = format!("Merge origin/{branch} there");
            prop_assert_eq!(section.contains(&merge_request), has_to_merge);
            let look_request = format!("Open changes in {folder}/ were there");
            prop_assert_eq!(section.contains(&look_request), has_to_look);
        }
    }
}
