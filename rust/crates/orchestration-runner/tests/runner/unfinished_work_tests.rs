use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use orchestration_runner::agents_file::AGENTS_FILE_NAME;
use orchestration_runner::unfinished_work::{
    UnfinishedWorkError, apply_repository_patch, read_repository_patch,
};
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::git_support::{clone_working_copy, run_git};
use crate::leftover_changes::{
    CREATED_FILE_NAMES, LeftoverChanges, ProjectAgentsFile,
    check_out_repository, leave_changes, leftover_changes,
};
use crate::support::{TestResult, to_case_error};

type ComparedContents = Vec<(Option<String>, Option<String>)>;

const UNFINISHED_WORK_CASES: u32 = 12;
const FRESH_FOLDER_NAME: &str = "fresh/app";
const PATCH_FILE_HEADER: &str = "diff --git a/";
const BROKEN_PATCH: &str = "diff --git a/none b/none\nnot a patch\n";

fn read_patch(
    worktree: &Path,
) -> TestResult<Result<String, UnfinishedWorkError>> {
    let runtime = Runtime::new()?;
    Ok(runtime.block_on(read_repository_patch(worktree)))
}

fn apply_patch(
    worktree: &Path,
    patch: &str,
) -> TestResult<Result<(), UnfinishedWorkError>> {
    let runtime = Runtime::new()?;
    Ok(runtime.block_on(apply_repository_patch(worktree, patch)))
}

fn clone_fresh_checkout(worktree: &Path) -> TestResult<(TempDir, PathBuf)> {
    let folder = tempfile::tempdir()?;
    let fresh =
        clone_working_copy(worktree, &folder.path().join(FRESH_FOLDER_NAME))?;
    Ok((folder, fresh))
}

fn read_file(worktree: &Path, file_name: &str) -> Option<String> {
    fs::read_to_string(worktree.join(file_name)).ok()
}

fn list_git_files(worktree: &Path) -> TestResult<BTreeSet<OsString>> {
    let mut file_names = BTreeSet::new();
    for entry in fs::read_dir(worktree.join(".git"))? {
        file_names.insert(entry?.file_name());
    }
    Ok(file_names)
}

fn describe_status(worktree: &Path) -> TestResult<String> {
    run_git(
        worktree,
        &["status", "--porcelain", "--untracked-files=all"],
    )
}

fn continue_in_fresh_checkout(
    changes: &LeftoverChanges,
) -> TestResult<(BTreeSet<String>, ComparedContents)> {
    let checkout = check_out_repository(changes.project_agents_file)?;
    let changed_files = leave_changes(&checkout.worktree, changes)?;
    let patch = read_patch(&checkout.worktree)??;
    let (_folder, fresh) = clone_fresh_checkout(&checkout.worktree)?;
    if !patch.is_empty() {
        apply_patch(&fresh, &patch)??;
    }

    let mut contents = Vec::new();
    for file_name in &changed_files {
        let left = read_file(&checkout.worktree, file_name);
        let continued = read_file(&fresh, file_name);
        contents.push((left, continued));
    }
    Ok((changed_files, contents))
}

#[test]
fn a_clean_checkout_has_no_unfinished_work() -> TestResult<()> {
    let changes = LeftoverChanges {
        tracked_file_changes: Vec::new(),
        created_files: BTreeSet::new(),
        rules_markdown: String::new(),
        project_agents_file: ProjectAgentsFile::Absent,
    };
    let checkout = check_out_repository(changes.project_agents_file)?;
    let patch = read_patch(&checkout.worktree)??;
    assert_eq!(patch, "");
    Ok(())
}

#[test]
fn a_patch_that_does_not_fit_is_refused() -> TestResult<()> {
    let checkout = check_out_repository(ProjectAgentsFile::Absent)?;
    let applied = apply_patch(&checkout.worktree, BROKEN_PATCH)?;
    assert!(
        matches!(applied, Err(UnfinishedWorkError::Git(_))),
        "{applied:?}"
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNFINISHED_WORK_CASES))]

    #[test]
    fn test_read_repository_patch_property_continues_in_a_fresh_checkout(
        changes in leftover_changes(0..4),
    ) {
        let (changed_files, contents) =
            continue_in_fresh_checkout(&changes).map_err(to_case_error)?;
        let compared = changed_files.iter().zip(contents);
        for (file_name, (left, continued)) in compared {
            if file_name != AGENTS_FILE_NAME {
                prop_assert_eq!(left, continued, "{}", file_name);
            }
        }
    }

    #[test]
    fn test_read_repository_patch_property_never_saves_the_agents_file(
        changes in leftover_changes(0..4),
    ) {
        let checkout = check_out_repository(changes.project_agents_file)
            .map_err(to_case_error)?;
        leave_changes(&checkout.worktree, &changes).map_err(to_case_error)?;
        let patch = read_patch(&checkout.worktree)
            .map_err(to_case_error)?
            .map_err(to_case_error)?;
        let agents_file_header =
            format!("{PATCH_FILE_HEADER}{AGENTS_FILE_NAME}");
        prop_assert!(!patch.contains(&agents_file_header), "{}", patch);
    }

    #[test]
    fn test_read_repository_patch_property_leaves_the_checkout_unchanged(
        changes in leftover_changes(0..4),
    ) {
        let checkout = check_out_repository(changes.project_agents_file)
            .map_err(to_case_error)?;
        leave_changes(&checkout.worktree, &changes).map_err(to_case_error)?;
        let status_before =
            describe_status(&checkout.worktree).map_err(to_case_error)?;
        read_patch(&checkout.worktree)
            .map_err(to_case_error)?
            .map_err(to_case_error)?;
        let status_after =
            describe_status(&checkout.worktree).map_err(to_case_error)?;
        prop_assert_eq!(status_before, status_after);
    }

    #[test]
    fn test_read_repository_patch_property_a_refusal_leaves_nothing_behind(
        file_name in CREATED_FILE_NAMES,
        content in "[a-z ]{1,20}",
    ) {
        let checkout = check_out_repository(ProjectAgentsFile::Absent)
            .map_err(to_case_error)?;
        let unreadable_file = checkout.worktree.join(file_name);
        fs::write(&unreadable_file, content)?;
        fs::set_permissions(&unreadable_file, Permissions::from_mode(0o0))?;
        let git_files_before =
            list_git_files(&checkout.worktree).map_err(to_case_error)?;

        let patch = read_patch(&checkout.worktree).map_err(to_case_error)?;

        let git_files_after =
            list_git_files(&checkout.worktree).map_err(to_case_error)?;
        prop_assert!(
            matches!(patch, Err(UnfinishedWorkError::Git(_))),
            "{patch:?}"
        );
        prop_assert_eq!(git_files_before, git_files_after);
    }
}
