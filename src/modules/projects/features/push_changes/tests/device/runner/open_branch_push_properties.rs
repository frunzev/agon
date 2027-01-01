use std::fs;
use std::path::PathBuf;

use agon_modules::projects::{BranchPusher, GitBranchPusher};
use agon_shared::git::{CloneWorktree, GitError};
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::runner::git_support::{
    TASK_BRANCH, check_out_worktree, run_git,
};
use crate::support::runner::support::{TestResult, to_case_error};

const GIT_CASES: u32 = 8;
const SHARED_FILE: &str = "shared.txt";
const OWN_FILE: &str = "own notes.txt";
const FIRST_TEXT: &str = "first";

struct OpenBranch {
    _folder: TempDir,
    project: PathBuf,
    worktree: CloneWorktree,
}

fn commit_text(folder: &std::path::Path, text: &str) -> TestResult<()> {
    fs::write(folder.join(SHARED_FILE), text)?;
    run_git(folder, &["add", "--all"])?;
    run_git(folder, &["commit", "--quiet", "--message", text])?;
    Ok(())
}

fn push(worktree: &CloneWorktree) -> TestResult<Result<(), GitError>> {
    let pushing = GitBranchPusher.push_branch(worktree, "HEAD", TASK_BRANCH);
    Ok(Runtime::new()?.block_on(pushing))
}

fn open_pushed_branch(folder_name: &str) -> TestResult<OpenBranch> {
    let folder = tempfile::tempdir()?;
    let project = folder.path().join(folder_name);
    fs::create_dir_all(&project)?;
    run_git(&project, &["init", "--quiet", "--initial-branch=main"])?;
    commit_text(&project, "start")?;
    let worktree = check_out_worktree(&project, folder.path())?;
    commit_text(&worktree.folder, FIRST_TEXT)?;
    push(&worktree)??;
    run_git(&project, &["switch", "--quiet", TASK_BRANCH])?;
    Ok(OpenBranch {
        _folder: folder,
        project,
        worktree,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GIT_CASES))]

    #[test]
    fn test_push_to_origin_property_the_open_branch_follows_the_push(
        folder_name in "[a-zA-Z' $é-]{1,12}[a-z]",
        pushed_text in "[a-z]{6,12}",
        has_own_file in any::<bool>(),
    ) {
        let open = open_pushed_branch(&folder_name).map_err(to_case_error)?;
        let own_file = open.project.join(OWN_FILE);
        if has_own_file {
            fs::write(&own_file, pushed_text.as_str())?;
        }
        commit_text(&open.worktree.folder, &pushed_text)
            .map_err(to_case_error)?;

        let pushed = push(&open.worktree).map_err(to_case_error)?;

        prop_assert!(pushed.is_ok(), "{:?}", pushed);
        let shown = fs::read_to_string(open.project.join(SHARED_FILE))?;
        let open_edits =
            run_git(&open.project, &["status", "--porcelain", "-uno"])
                .map_err(to_case_error)?;
        prop_assert_eq!(shown, pushed_text);
        prop_assert_eq!(open_edits, "");
        prop_assert_eq!(own_file.exists(), has_own_file);
    }

    #[test]
    fn test_push_to_origin_property_open_edits_are_never_overwritten(
        edited_text in "[A-Z]{6,12}",
        pushed_text in "[a-z]{6,12}",
        is_staged in any::<bool>(),
    ) {
        let open = open_pushed_branch("api").map_err(to_case_error)?;
        fs::write(open.project.join(SHARED_FILE), &edited_text)?;
        if is_staged {
            run_git(&open.project, &["add", "--all"])
                .map_err(to_case_error)?;
        }
        commit_text(&open.worktree.folder, &pushed_text)
            .map_err(to_case_error)?;

        let pushed = push(&open.worktree).map_err(to_case_error)?;

        let has_plain_reason =
            matches!(pushed, Err(GitError::OpenEditsInFolder(_)));
        let kept = fs::read_to_string(open.project.join(SHARED_FILE))?;
        let branch_text = run_git(
            &open.project,
            &["show", &format!("{TASK_BRANCH}:{SHARED_FILE}")],
        )
        .map_err(to_case_error)?;
        prop_assert!(has_plain_reason, "{:?}", pushed);
        prop_assert_eq!(kept, edited_text);
        prop_assert_eq!(branch_text, FIRST_TEXT);
    }
}
