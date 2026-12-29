use orchestration_hub::guarded_git::{
    GitEnvironment, guard_git, guard_git_push,
};
use orchestration_runner::branch_pusher::{BranchPusher, GitBranchPusher};
use orchestration_runner::git_command::{
    GitError, choose_push_guard, guard_push,
};
use orchestration_runner::unpushed_commits::list_unpushed_commits;
use proptest::collection::vec;
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::git_support::{
    branch_subjects, clone_working_copy, commit_empty, create_bare_origin,
    describe_own_clone, list_commits, list_pushed_commits,
    list_server_commits, run_git,
};
use crate::support::{TestResult, to_case_error};

const TASK_BRANCH: &str = "task/fix-the-build";
const ABSOLUTE_FOLDER: &str = "/[a-zA-Z0-9 ._/-]{0,30}";
const RELATIVE_FOLDER: &str = "[a-zA-Z0-9 ._][a-zA-Z0-9 ._/-]{0,30}";
const SETTING_CASES: u32 = 4;

fn guard_push_with_setting(hooks_folder: &str) -> TestResult<GitEnvironment> {
    let folder = tempfile::tempdir()?;
    run_git(folder.path(), &["init", "--quiet"])?;
    run_git(folder.path(), &["config", "core.hooksPath", hooks_folder])?;
    let worktree = describe_own_clone(folder.path());
    Ok(Runtime::new()?.block_on(guard_push(&worktree))?)
}

struct ListedPush {
    before_push: Vec<String>,
    after_push: Vec<String>,
    pushed_commits: Vec<String>,
    kept_commits: Vec<String>,
    pushed_subjects: Vec<String>,
}

fn push_commits_to_bare_origin(
    subjects: &[String],
    late_subjects: &[String],
) -> TestResult<ListedPush> {
    let runtime = Runtime::new()?;
    let folder = tempfile::tempdir()?;
    let origin = create_bare_origin(folder.path(), "app", &[])?;
    let working_copy =
        clone_working_copy(&origin, &folder.path().join("work/app"))?;
    run_git(&working_copy, &["switch", "--quiet", "-c", TASK_BRANCH])?;
    for subject in subjects {
        commit_empty(&working_copy, subject)?;
    }
    let commit = run_git(&working_copy, &["rev-parse", "HEAD"])?;
    for subject in late_subjects {
        commit_empty(&working_copy, subject)?;
    }

    let worktree = describe_own_clone(&working_copy);
    let server_commits = list_server_commits(&origin)?;
    let listing = list_unpushed_commits(&worktree, &commit, &server_commits);
    let before_push = runtime.block_on(listing)?;
    let pushing = GitBranchPusher.push_branch(&worktree, &commit, TASK_BRANCH);
    runtime.block_on(pushing)?;
    let server_commits = list_server_commits(&origin)?;
    let listing = list_unpushed_commits(&worktree, "HEAD", &server_commits);
    let after_push = runtime.block_on(listing)?;
    let mut pushed_subjects = branch_subjects(&origin, TASK_BRANCH)?;
    pushed_subjects.retain(|subject| subject != "Start");
    Ok(ListedPush {
        before_push,
        after_push,
        pushed_commits: list_pushed_commits(&origin, TASK_BRANCH)?,
        kept_commits: list_commits(&working_copy, &format!("{commit}..HEAD"))?,
        pushed_subjects,
    })
}

#[tokio::test]
async fn reports_a_push_that_git_refuses() -> TestResult<()> {
    let folder = tempfile::tempdir()?;
    run_git(folder.path(), &["init", "--quiet"])?;
    commit_empty(folder.path(), "Local only")?;

    let worktree = describe_own_clone(folder.path());
    let pushing = GitBranchPusher.push_branch(&worktree, "HEAD", TASK_BRANCH);
    let pushed = pushing.await;

    assert!(matches!(pushed, Err(GitError::Failed { .. })));
    Ok(())
}

proptest! {
    #[test]
    fn test_choose_push_guard_property_only_an_absolute_folder_keeps_hooks(
        absolute_folder in ABSOLUTE_FOLDER,
        relative_folder in RELATIVE_FOLDER,
    ) {
        let while_absolute = choose_push_guard(&absolute_folder);
        let while_relative = choose_push_guard(&relative_folder);

        prop_assert_eq!(while_absolute, guard_git_push());
        prop_assert_eq!(while_relative, guard_git());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETTING_CASES))]

    #[test]
    fn test_guard_push_property_a_relative_setting_turns_the_hooks_off(
        absolute_folder in ABSOLUTE_FOLDER,
        relative_folder in RELATIVE_FOLDER,
    ) {
        let while_absolute =
            guard_push_with_setting(&absolute_folder).map_err(to_case_error)?;
        let while_relative =
            guard_push_with_setting(&relative_folder).map_err(to_case_error)?;

        prop_assert_eq!(while_absolute, guard_git_push());
        prop_assert_eq!(while_relative, guard_git());
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_push_branch_property_moves_every_commit_up_to_the_named_one(
        subjects in vec("[a-zA-Z0-9][a-zA-Z0-9 ,.:_-]{0,20}[a-zA-Z0-9]", 0..4),
        late_subjects in vec("[a-z]{1,10}", 0..4),
    ) {
        let push = push_commits_to_bare_origin(&subjects, &late_subjects)
            .map_err(to_case_error)?;

        prop_assert_eq!(push.pushed_subjects, subjects);
        prop_assert_eq!(push.kept_commits.len(), late_subjects.len());
    }

    #[test]
    fn test_list_unpushed_commits_property_names_the_very_commits_that_go(
        subjects in vec("[ab]", 1..4),
        late_subjects in vec("[ab]", 0..4),
    ) {
        let push = push_commits_to_bare_origin(&subjects, &late_subjects)
            .map_err(to_case_error)?;

        prop_assert_eq!(push.before_push, push.pushed_commits);
        prop_assert_eq!(push.after_push, push.kept_commits);
    }
}
