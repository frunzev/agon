use std::path::Path;

use agon_modules::projects::{BranchPusher, GitBranchPusher};
use agon_modules::tasks::apply_repository_patch;
use agon_shared::git::CloneWorktree;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use tokio::runtime::Runtime;

use crate::support::runner::git_support::{
    TASK_BRANCH, check_out_worktree, commit_empty, create_bare_origin,
    list_pushed_branches, read_work_patch, run_git,
};
use crate::support::runner::shared_tasks::change_file;
use crate::support::runner::support::{TestResult, to_case_error};

const COMMITTED_WORK_CASES: u32 = 8;
const PROJECT_FILES: [(&str, &str); 2] =
    [("first.txt", "first\n"), ("second.txt", "second\n")];
const WORKED_FILE_NAMES: [&str; 4] =
    ["first.txt", "second.txt", "third.txt", "café \"menu\".txt"];
const LATIN_FILE_NAME: &str = "latin.txt";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorkEnding {
    LeftOpen,
    Committed,
    Pushed,
}

#[derive(Clone, Debug)]
struct WorkPiece {
    file_name: &'static str,
    content: Option<Vec<u8>>,
    ending: WorkEnding,
}

fn any_work_ending() -> impl Strategy<Value = WorkEnding> {
    prop_oneof![
        Just(WorkEnding::LeftOpen),
        Just(WorkEnding::Committed),
        Just(WorkEnding::Pushed),
    ]
}

prop_compose! {
    pub fn any_latin_text()(
        start in "[a-z]{1,8}",
        accented_letter in 0xC0_u8..=0xFF,
        ending in "[a-z]{0,8}\n",
    ) -> Vec<u8> {
        let mut latin_text = start.into_bytes();
        latin_text.push(accented_letter);
        latin_text.extend(ending.into_bytes());
        latin_text
    }
}

fn any_content() -> impl Strategy<Value = Vec<u8>> {
    let any_text = "[a-z]{0,8}\n".prop_map(String::into_bytes);
    prop_oneof![any_text, any_latin_text(), vec(any::<u8>(), 0..24)]
}

prop_compose! {
    fn any_work_piece()(
        file_name in select(WORKED_FILE_NAMES.to_vec()),
        content in option::of(any_content()),
        ending in any_work_ending(),
    ) -> WorkPiece {
        WorkPiece { file_name, content, ending }
    }
}

async fn do_work(
    worktree: &CloneWorktree,
    piece: &WorkPiece,
) -> TestResult<()> {
    let folder = &worktree.folder;
    change_file(folder, piece.file_name, piece.content.as_deref())?;
    if piece.ending == WorkEnding::LeftOpen {
        return Ok(());
    }

    run_git(folder, &["add", "--all"])?;
    commit_empty(folder, "Work")?;
    if piece.ending == WorkEnding::Pushed {
        GitBranchPusher
            .push_branch(worktree, "HEAD", TASK_BRANCH)
            .await?;
    }
    Ok(())
}

fn check_out_on_next_runner(
    origin: &Path,
    root: &Path,
) -> TestResult<CloneWorktree> {
    let worktree = check_out_worktree(origin, root)?;
    if !list_pushed_branches(origin)?.is_empty() {
        let pushed_branch = format!("origin/{TASK_BRANCH}");
        let continuing = ["reset", "--quiet", "--hard", &pushed_branch];
        run_git(&worktree.folder, &continuing)?;
    }
    Ok(worktree)
}

fn describe_files(worktree: &CloneWorktree) -> TestResult<String> {
    run_git(&worktree.folder, &["add", "--all"])?;
    run_git(&worktree.folder, &["write-tree"])
}

async fn carry_work_over(
    pieces: &[WorkPiece],
) -> TestResult<(String, String)> {
    let folder = tempfile::tempdir()?;
    let origin = create_bare_origin(folder.path(), "app", &PROJECT_FILES)?;
    let dead_runner = folder.path().join("dead-runner");
    let worked = check_out_worktree(&origin, &dead_runner)?;
    for piece in pieces {
        do_work(&worked, piece).await?;
    }
    let patch = read_work_patch(&worked).await?;

    let next_runner = folder.path().join("next-runner");
    let continued = check_out_on_next_runner(&origin, &next_runner)?;
    if !patch.is_empty() {
        apply_repository_patch(&continued, &patch).await?;
    }
    Ok((describe_files(&worked)?, describe_files(&continued)?))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COMMITTED_WORK_CASES))]

    #[test]
    fn test_read_repository_patch_property_every_byte_reaches_the_next_runner(
        mut pieces in vec(any_work_piece(), 1..5),
        latin_text in any_latin_text(),
    ) {
        pieces.push(WorkPiece {
            file_name: LATIN_FILE_NAME,
            content: Some(latin_text),
            ending: WorkEnding::LeftOpen,
        });
        let runtime = Runtime::new()?;
        let (worked_files, continued_files) = runtime
            .block_on(carry_work_over(&pieces))
            .map_err(to_case_error)?;
        prop_assert_eq!(continued_files, worked_files);
    }
}
