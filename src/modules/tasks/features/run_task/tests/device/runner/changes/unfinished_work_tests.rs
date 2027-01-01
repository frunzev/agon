use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime};

use agon_modules::tasks::{UnfinishedWorkError, apply_repository_patch};
use agon_shared::git::{CloneWorktree, locate_live_index};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::git_support::{
    commit_empty, read_work_patch, run_git,
};
use crate::support::runner::leftover_changes::{
    AGENTS_FILE_NAME, LeftoverChanges, ProjectAgentsFile,
    check_out_repository, leave_changes, leftover_changes,
};
use crate::support::runner::support::{TestResult, to_case_error};

const UNFINISHED_WORK_CASES: u32 = 6;
const EDITED_FILE: &str = "first.txt";
const PATCH_FILE_HEADER: &str = "diff --git a/";
const BROKEN_PATCH: &str = "diff --git a/none b/none\nnot a patch\n";

fn date_file(file: &Path, at: SystemTime) -> io::Result<()> {
    File::options().write(true).open(file)?.set_modified(at)
}

fn read_patch(
    worktree: &CloneWorktree,
) -> TestResult<Result<String, UnfinishedWorkError>> {
    let runtime = Runtime::new()?;
    Ok(runtime.block_on(read_work_patch(worktree)))
}

fn apply_patch(
    worktree: &CloneWorktree,
    patch: &str,
) -> TestResult<Result<(), UnfinishedWorkError>> {
    let runtime = Runtime::new()?;
    Ok(runtime.block_on(apply_repository_patch(worktree, patch)))
}

#[test]
fn a_clean_checkout_has_no_unfinished_work() -> TestResult<()> {
    let changes = LeftoverChanges {
        tracked_file_changes: Vec::new(),
        created_files: BTreeSet::new(),
        written_agents_notes: None,
        project_agents_file: ProjectAgentsFile::Absent,
    };
    let checkout = check_out_repository(changes.project_agents_file)?;
    let patch = read_patch(&checkout.clone_worktree)??;
    assert_eq!(patch, "");
    Ok(())
}

#[test]
fn a_patch_that_does_not_fit_is_refused() -> TestResult<()> {
    let checkout = check_out_repository(ProjectAgentsFile::Absent)?;
    let applied = apply_patch(&checkout.clone_worktree, BROKEN_PATCH)?;
    assert!(
        matches!(applied, Err(UnfinishedWorkError::Git(_))),
        "{applied:?}"
    );
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNFINISHED_WORK_CASES))]

    #[test]
    fn test_read_repository_patch_property_saves_what_the_agent_wrote_for_agents(
        changes in leftover_changes(0..4),
        is_committed in any::<bool>(),
    ) {
        let checkout = check_out_repository(changes.project_agents_file)
            .map_err(to_case_error)?;
        let worktree = &checkout.worktree;
        leave_changes(worktree, &changes).map_err(to_case_error)?;
        if is_committed {
            run_git(worktree, &["add", "--all"]).map_err(to_case_error)?;
            commit_empty(worktree, "Work").map_err(to_case_error)?;
        }
        let patch = read_patch(&checkout.clone_worktree)
            .map_err(to_case_error)?
            .map_err(to_case_error)?;
        let agents_file_header =
            format!("{PATCH_FILE_HEADER}{AGENTS_FILE_NAME}");
        prop_assert_eq!(
            patch.contains(&agents_file_header),
            changes.written_agents_notes.is_some(),
            "{}",
            patch
        );
    }

    #[test]
    fn test_read_repository_patch_property_an_edit_in_the_same_second_counts(
        text in "[a-z]{8}",
    ) {
        prop_assume!(text != "original");
        let checkout = check_out_repository(ProjectAgentsFile::Absent)
            .map_err(to_case_error)?;
        let worktree = &checkout.clone_worktree;
        let file = worktree.folder.join(EDITED_FILE);
        let earlier = SystemTime::now() - Duration::from_mins(1);
        date_file(&file, earlier)?;
        run_git(&worktree.folder, &["add", EDITED_FILE])
            .map_err(to_case_error)?;
        let index = locate_live_index(worktree).map_err(to_case_error)?;
        date_file(&index, earlier)?;
        fs::write(&file, format!("{text}\n"))?;
        date_file(&file, earlier)?;

        let patch = read_patch(worktree)
            .map_err(to_case_error)?
            .map_err(to_case_error)?;

        prop_assert!(patch.contains(&text), "{patch}");
    }
}
