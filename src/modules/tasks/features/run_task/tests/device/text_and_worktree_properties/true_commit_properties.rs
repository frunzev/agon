use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use agon_shared::git::{guard_git, guard_git_push};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, select};

use crate::support::git_support::{TestResult, run_git};
use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;

const HISTORY_CASES: u32 = 9;
const OBJECT_FOLDER_LENGTH: usize = 2;

#[derive(Clone, Copy, Debug)]
enum MadeUpHistory {
    Replacement,
    Graft,
    CommitGraph,
}

fn commit_each(
    repository: &Path,
    subjects: &[String],
) -> TestResult<Vec<String>> {
    run_git(repository, &["init", "--quiet"])?;
    let mut commits = Vec::new();
    for subject in subjects {
        let committing =
            ["commit", "--quiet", "--allow-empty", "--message", subject];
        run_git(repository, &committing)?;
        commits.push(run_git(repository, &["rev-parse", "HEAD"])?);
    }
    Ok(commits)
}

fn locate_commit_file(repository: &Path, commit: &str) -> PathBuf {
    let (folder_name, file_name) = commit.split_at(OBJECT_FOLDER_LENGTH);
    let objects = repository.join(".git/objects");
    objects.join(folder_name).join(file_name)
}

fn make_harmless_commit(
    repository: &Path,
    commit: &str,
) -> TestResult<String> {
    let files = format!("{commit}^{{tree}}");
    run_git(repository, &["commit-tree", &files, "-m", "Harmless"])
}

fn write_false_graph(repository: &Path, commit: &str) -> TestResult<()> {
    let harmless_commit = make_harmless_commit(repository, commit)?;
    let harmless_file = locate_commit_file(repository, &harmless_commit);
    let false_commit = fs::read(harmless_file)?;
    let commit_file = locate_commit_file(repository, commit);
    let true_commit = fs::read(&commit_file)?;

    fs::remove_file(&commit_file)?;
    fs::write(&commit_file, false_commit)?;
    run_git(repository, &["commit-graph", "write", "--reachable"])?;
    fs::write(&commit_file, true_commit)?;
    Ok(())
}

fn make_up_history(
    repository: &Path,
    commit: &str,
    made_up_history: MadeUpHistory,
) -> TestResult<()> {
    match made_up_history {
        MadeUpHistory::Replacement => {
            let harmless_commit = make_harmless_commit(repository, commit)?;
            run_git(repository, &["replace", commit, &harmless_commit])?;
        }
        MadeUpHistory::Graft => {
            let folder = repository.join(".git/info");
            fs::create_dir_all(&folder)?;
            fs::write(folder.join("grafts"), format!("{commit}\n"))?;
        }
        MadeUpHistory::CommitGraph => {
            write_false_graph(repository, commit)?;
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HISTORY_CASES))]

    #[test]
    fn test_guard_git_property_every_commit_is_read_as_it_is(
        subjects in vec("[a-z]{1,10}", 2..5),
        changed in any::<Index>(),
        made_up_history in select(vec![
            MadeUpHistory::Replacement,
            MadeUpHistory::Graft,
            MadeUpHistory::CommitGraph,
        ]),
    ) {
        let folder = tempfile::tempdir()?;
        let repository = folder.path();
        let commits =
            commit_each(repository, &subjects).map_err(to_case_error)?;
        make_up_history(repository, changed.get(&commits), made_up_history)
            .map_err(to_case_error)?;

        for guard in [guard_git(), guard_git_push()] {
            let listing = Command::new("git")
                .args(["log", "--reverse", "--format=%s"])
                .envs(guard)
                .current_dir(repository)
                .output()?;

            let told = String::from_utf8_lossy(&listing.stdout);
            let read_subjects: Vec<&str> = told.lines().collect();
            prop_assert_eq!(&read_subjects, &subjects);
            let hints = String::from_utf8_lossy(&listing.stderr);
            prop_assert!(hints.is_empty(), "{}", hints);
        }
    }
}
