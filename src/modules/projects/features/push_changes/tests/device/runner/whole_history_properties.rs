use std::fs;
use std::path::PathBuf;

use agon_modules::projects::list_unpushed_commits;
use agon_shared::git::GitError;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::runner::git_support::{
    clone_working_copy, commit_empty, create_bare_origin, describe_own_clone,
    list_commits, list_server_commits, run_git,
};
use crate::support::runner::push_merging_execution_tests::locate_commit_file;
use crate::support::runner::support::{TestResult, to_case_error};

const HISTORY_CASES: u32 = 4;
const OWN_COMMITS: &str = "origin/main..HEAD";

struct CommittedClone {
    _folder: TempDir,
    origin: PathBuf,
    working_copy: PathBuf,
    own_ids: Vec<String>,
}

fn clone_and_commit(subjects: &[String]) -> TestResult<CommittedClone> {
    let folder = tempfile::tempdir()?;
    let origin = create_bare_origin(folder.path(), "app", &[])?;
    let working_copy =
        clone_working_copy(&origin, &folder.path().join("work/app"))?;
    for subject in subjects {
        commit_empty(&working_copy, subject)?;
    }

    let listed_ids = run_git(&working_copy, &["rev-list", OWN_COMMITS])?;
    let own_ids = listed_ids.lines().map(ToString::to_string).collect();
    Ok(CommittedClone {
        _folder: folder,
        origin,
        working_copy,
        own_ids,
    })
}

fn list_shown_commits(
    clone: &CommittedClone,
) -> TestResult<Result<Vec<String>, GitError>> {
    let worktree = describe_own_clone(&clone.working_copy);
    let server_commits = list_server_commits(&clone.origin)?;
    let listing = list_unpushed_commits(&worktree, "HEAD", &server_commits);
    Ok(Runtime::new()?.block_on(listing))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HISTORY_CASES))]

    #[test]
    fn test_list_unpushed_commits_property_a_cut_clone_shows_all(
        subjects in vec("[a-z]{1,10}", 2..5),
        history_start in any::<Index>(),
    ) {
        let clone = clone_and_commit(&subjects).map_err(to_case_error)?;
        let own_commits = list_commits(&clone.working_copy, OWN_COMMITS)
            .map_err(to_case_error)?;
        let first_commit = history_start.get(&clone.own_ids);
        let shallow_file = clone.working_copy.join(".git/shallow");
        fs::write(shallow_file, format!("{first_commit}
"))?;

        let shown_commits =
            list_shown_commits(&clone).map_err(to_case_error)??;

        prop_assert_eq!(shown_commits.len(), subjects.len());
        prop_assert_eq!(shown_commits, own_commits);
    }

    #[test]
    fn test_list_unpushed_commits_property_a_lost_commit_ends_the_listing(
        subjects in vec("[a-z]{1,10}", 2..5),
        lost_commit in any::<Index>(),
    ) {
        let clone = clone_and_commit(&subjects).map_err(to_case_error)?;
        let lost_id = lost_commit.get(&clone.own_ids[1..]);
        let commit_file = locate_commit_file(&clone.working_copy, lost_id)
            .map_err(to_case_error)?;
        fs::remove_file(commit_file)?;

        let listing = list_shown_commits(&clone).map_err(to_case_error)?;

        let has_failed = matches!(listing, Err(GitError::Failed { .. }));
        prop_assert!(has_failed, "{:?}", listing);
    }
}
