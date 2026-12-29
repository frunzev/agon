use orchestration_runner::branch_pusher::{BranchPusher, GitBranchPusher};
use orchestration_runner::git_command::GitError;
use orchestration_runner::pushed_commit_merging::merge_pushed_commits;
use proptest::prelude::*;
use proptest::sample::subsequence;
use tokio::runtime::Runtime;

use crate::git_support::run_git;
use crate::shared_tasks::{SharedTask, TaskCopy};
use crate::support::{TestResult, to_case_error};

const GIT_CASES: u32 = 8;
const HERE: usize = 0;
const ELSEWHERE: usize = 1;
const CHANGED_FILES: [&str; 3] = ["first.txt", "second.txt", "third.txt"];
const OWN_TEXT: &str = "own";
const PUSHED_TEXT: &str = "pushed";
const CONFLICT: &str = "CONFLICT";

struct BothSides {
    task: SharedTask,
    here: TaskCopy,
    own_commit: String,
    pushed_commit: String,
}

fn commit_on_both_sides(
    own_files: &[&str],
    pushed_files: &[&str],
) -> TestResult<BothSides> {
    let task = SharedTask::titled("shared-work", &[])?;
    let here = task.prepare_on(HERE)?;
    let mut pushed_commit = here.read_commit()?;
    here.commit_files(own_files, OWN_TEXT)?;
    if !pushed_files.is_empty() {
        let elsewhere = task.prepare_on(ELSEWHERE)?;
        elsewhere.commit_files(pushed_files, PUSHED_TEXT)?;
        elsewhere.push()?;
        pushed_commit = elsewhere.read_commit()?;
    }
    here.fetch()?;
    let own_commit = here.read_commit()?;
    Ok(BothSides {
        task,
        here,
        own_commit,
        pushed_commit,
    })
}

fn merge_and_push(
    sides: &BothSides,
) -> TestResult<Result<Option<String>, GitError>> {
    let TaskCopy {
        worktree, branch, ..
    } = &sides.here;
    Runtime::new()?.block_on(async {
        let merging = merge_pushed_commits(
            worktree,
            branch,
            &sides.pushed_commit,
            &sides.own_commit,
        )
        .await;
        if let Ok(Some(commit)) = &merging {
            GitBranchPusher
                .push_branch(worktree, commit, branch)
                .await?;
        }
        Ok(merging)
    })
}

fn check_pushed_files(
    sides: &BothSides,
    file_names: &[&str],
    expected_text: &str,
) -> Result<(), TestCaseError> {
    for file_name in file_names {
        let pushed_file = format!("{}:{file_name}", sides.here.branch);
        let text = run_git(&sides.task.origin, &["show", &pushed_file])
            .map_err(to_case_error)?;
        prop_assert_eq!(text, expected_text);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_merge_pushed_commits_property_both_sides_arrive_or_none_is_lost(
        own_files in subsequence(CHANGED_FILES.to_vec(), 1..=3),
        pushed_files in subsequence(CHANGED_FILES.to_vec(), 0..=3),
    ) {
        let sides = commit_on_both_sides(&own_files, &pushed_files)
            .map_err(to_case_error)?;

        let merging = merge_and_push(&sides).map_err(to_case_error)?;

        let has_conflict =
            own_files.iter().any(|name| pushed_files.contains(name));
        match merging {
            Ok(None) => prop_assert!(pushed_files.is_empty()),
            Ok(Some(_)) => {
                prop_assert!(!has_conflict);
                check_pushed_files(&sides, &own_files, OWN_TEXT)?;
                check_pushed_files(&sides, &pushed_files, PUSHED_TEXT)?;
            }
            Err(problem) => {
                prop_assert!(has_conflict);
                prop_assert!(problem.to_string().contains(CONFLICT));
            }
        }
        let kept_commit = sides.here.read_commit().map_err(to_case_error)?;
        prop_assert_eq!(&kept_commit, &sides.own_commit);
    }
}
