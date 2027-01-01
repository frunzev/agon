use std::collections::BTreeSet;
use std::fs;

use agon_modules::agents::describe_agent_kind;
use agon_modules::tasks::{
    COMMITTER_NAME, combine_change_commit_subjects,
    commit_uncommitted_changes, compose_change_commit_subject,
};
use agon_shared::git::{CloneWorktree, GitError};
use agon_shared::policies::ProtectedFiles;
use proptest::collection::{btree_set, vec};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::assignments::any_agent_kind;
use crate::support::runner::git_support::{
    commit_changes, describe_own_clone,
};
use crate::support::runner::leftover_changes::{
    CREATED_CONTENT, CREATED_FILE_NAMES, CheckedOutRepository,
    LeftoverChanges, PROJECT_AGENTS_NOTES, ProjectAgentsFile,
    check_out_repository, committed_agents_file, files_in_last_commit,
    leave_changes, leftover_changes,
};
use crate::support::runner::support::{TestResult, to_case_error};

const SUBJECT: &str = "build: changes from Codex";
const SECRET_FILES: &str = "([a-z]{1,5}/)?\\.env(\\.[a-z]{1,5})?";
const STEP_SUBJECT_SEPARATOR: &str = "; ";

fn commit_with_runtime(
    worktree: &CloneWorktree,
    subject: &str,
) -> TestResult<Result<(), GitError>> {
    let runtime = Runtime::new()?;
    Ok(runtime.block_on(commit_changes(worktree, subject)))
}

fn commit_left_changes(
    changes: &LeftoverChanges,
) -> TestResult<CheckedOutRepository> {
    let repository = check_out_repository(changes.project_agents_file)?;
    leave_changes(&repository.worktree, changes)?;
    commit_with_runtime(&repository.clone_worktree, SUBJECT)??;
    Ok(repository)
}

#[test]
fn commits_under_the_agon_runner_name() {
    assert_eq!(COMMITTER_NAME, "Agon Runner");
}

#[tokio::test]
async fn reports_a_folder_that_is_not_a_repository() -> TestResult<()> {
    let folder = tempfile::tempdir()?;
    fs::write(folder.path().join("notes.txt"), CREATED_CONTENT)?;

    let worktree = describe_own_clone(folder.path());
    let committed = commit_changes(&worktree, SUBJECT).await;

    assert!(matches!(committed, Err(GitError::NoOwnRepository(_))));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_compose_change_commit_subject_property_names_step_then_agent(
        step_name in "[a-z0-9-]{1,40}",
        agent in any_agent_kind(),
    ) {
        let subject = compose_change_commit_subject(&step_name, agent);

        let step_prefix = format!("{step_name}: ");
        let agent_ending = format!(" {}", describe_agent_kind(agent));
        prop_assert!(subject.starts_with(&step_prefix));
        prop_assert!(subject.ends_with(&agent_ending));
        prop_assert!(!subject.contains('\n'));
    }

    #[test]
    fn test_combine_change_commit_subjects_property_names_every_step_in_order(
        step_names in vec("[a-z0-9-]{1,20}", 1..5),
        agent in any_agent_kind(),
    ) {
        let mut step_subjects = Vec::new();
        for step_name in &step_names {
            let step_subject = compose_change_commit_subject(step_name, agent);
            step_subjects.push(step_subject);
        }

        let subject = combine_change_commit_subjects(&step_subjects);

        let named_subjects: Vec<&str> =
            subject.split(STEP_SUBJECT_SEPARATOR).collect();
        prop_assert_eq!(named_subjects, step_subjects);
        prop_assert!(!subject.contains('\n'));
    }

    #[test]
    fn test_commit_uncommitted_changes_property_commits_the_notes_for_agents(
        changes in leftover_changes(0..3),
    ) {
        let repository =
            commit_left_changes(&changes).map_err(to_case_error)?;
        let worktree = &repository.worktree;

        let committed =
            committed_agents_file(worktree).map_err(to_case_error)?;
        let notes_before = match changes.project_agents_file {
            ProjectAgentsFile::Tracked => {
                Some(PROJECT_AGENTS_NOTES.to_string())
            }
            ProjectAgentsFile::Absent => None,
        };
        let expected = changes.written_agents_notes.or(notes_before);
        prop_assert_eq!(committed, expected);
    }

    #[test]
    fn test_commit_uncommitted_changes_property_new_secrets_stay_out(
        secrets in btree_set(SECRET_FILES, 1..3),
        file_name in CREATED_FILE_NAMES,
    ) {
        let repository = check_out_repository(ProjectAgentsFile::Absent)
            .map_err(to_case_error)?;
        for name in secrets.iter().chain([&file_name]) {
            let file = repository.worktree.join(name);
            fs::create_dir_all(file.parent().unwrap_or(&file))?;
            fs::write(file, CREATED_CONTENT)?;
        }

        let protected_files = ProtectedFiles::default();
        let committing = commit_uncommitted_changes(
            &repository.clone_worktree,
            SUBJECT,
            &protected_files,
        );
        let left_out =
            Runtime::new()?.block_on(committing).map_err(to_case_error)?;

        let committed = files_in_last_commit(&repository.worktree)
            .map_err(to_case_error)?;
        prop_assert_eq!(Vec::from_iter(committed), [file_name]);
        prop_assert_eq!(BTreeSet::from_iter(left_out), secrets);
    }
}
