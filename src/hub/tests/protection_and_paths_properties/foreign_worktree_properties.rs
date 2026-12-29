use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use orchestration_core::repository_files::FilePreview;
use orchestration_hub::repository_reading::{
    RepositoryReadError, RepositoryReader,
};
use proptest::prelude::*;

use crate::forged_records::forge_worktree_record;
use crate::git_support::run_git;
use crate::protection_and_paths_properties::hook_running::to_case_error;
use crate::protection_and_paths_properties::repository_copies::{
    CaseResult, FileTree, REPOSITORY_CASES, RepositoryCopy, create_repository,
    write_file,
};

const PROJECT_FILE: &str = "project.txt";
const PRIVATE_FILE: &str = "private.txt";
const COMMITTED: &str = "committed";

#[derive(Clone, Copy, Debug)]
enum Disguise {
    OwnRepository,
    OtherRepository,
}

fn any_disguise() -> impl Strategy<Value = Disguise> {
    prop_oneof![
        Just(Disguise::OwnRepository),
        Just(Disguise::OtherRepository),
    ]
}

fn create_project() -> CaseResult<RepositoryCopy> {
    let copy = create_repository()?;
    let committed = COMMITTED.as_bytes().to_vec();
    let files = FileTree::from([(PROJECT_FILE.to_owned(), committed)]);
    copy.commit_tree(&files)?;
    Ok(copy)
}

fn add_private_folder(
    copy: &RepositoryCopy,
    disguise: Disguise,
    private_text: &str,
) -> CaseResult<PathBuf> {
    let folder = copy.root.with_file_name("private");
    write_file(&folder, PRIVATE_FILE, private_text.as_bytes())?;
    write_file(&folder, PROJECT_FILE, private_text.as_bytes())?;
    run_git(&folder, &["init"]).map_err(to_case_error)?;
    if matches!(disguise, Disguise::OtherRepository) {
        let kept_git = folder.with_file_name("private-git");
        fs::rename(folder.join(".git"), &kept_git).map_err(to_case_error)?;
        let pointer = format!("gitdir: {}\n", kept_git.display());
        write_file(&folder, ".git", pointer.as_bytes())?;
    }
    Ok(folder)
}

fn read_text(reader: &RepositoryReader, branch: &str) -> CaseResult<String> {
    let file = reader
        .read_file(branch, PROJECT_FILE)
        .map_err(to_case_error)?;
    match file.preview {
        FilePreview::Text { text } => Ok(text),
        other => Err(to_case_error(format!("not a text: {other:?}"))),
    }
}

fn is_private_file_missing(reader: &RepositoryReader, branch: &str) -> bool {
    let read = reader.read_file(branch, PRIVATE_FILE);
    matches!(read, Err(RepositoryReadError::NotFound(_)))
}

fn check_out_beside(
    copy: &RepositoryCopy,
    branch: &str,
) -> CaseResult<PathBuf> {
    let worktree = copy.root.with_file_name("worktree");
    let worktree_text = worktree.display().to_string();
    copy.git(&["worktree", "add", &worktree_text, branch])?;
    Ok(worktree)
}

fn replace_with_link(worktree: &Path, target: &Path) -> CaseResult<()> {
    let moved = worktree.with_file_name("moved");
    fs::rename(worktree, &moved).map_err(to_case_error)?;
    fs::remove_dir_all(target.join(".git")).map_err(to_case_error)?;
    fs::copy(moved.join(".git"), target.join(".git"))
        .map_err(to_case_error)?;
    symlink(target, worktree).map_err(to_case_error)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPOSITORY_CASES))]

    #[test]
    fn test_find_listed_worktree_property_forged_records_show_nothing(
        name in "[a-z]{1,8}",
        disguise in any_disguise(),
        private_text in "[a-z]{1,20}-private",
    ) {
        let copy = create_project()?;
        let branch = format!("task/{name}");
        copy.git(&["branch", &branch])?;
        let private = add_private_folder(&copy, disguise, &private_text)?;
        let git_folder = copy.root.join(".git");
        forge_worktree_record(&git_folder, "forged", &private, &branch)
            .map_err(to_case_error)?;
        let reader = copy.open_reader()?;

        prop_assert!(is_private_file_missing(&reader, &branch));
        prop_assert_eq!(read_text(&reader, &branch)?, COMMITTED);
    }

    #[test]
    fn test_find_listed_worktree_property_forged_records_hide_no_worktree(
        name in "[a-z]{1,8}",
        disguise in any_disguise(),
        unsaved in "[a-z]{1,20}-unsaved",
    ) {
        let copy = create_project()?;
        let branch = format!("task/{name}");
        copy.git(&["branch", &branch])?;
        let worktree = check_out_beside(&copy, &branch)?;
        write_file(&worktree, PROJECT_FILE, unsaved.as_bytes())?;
        let private = add_private_folder(&copy, disguise, "private")?;
        let git_folder = copy.root.join(".git");
        forge_worktree_record(&git_folder, "a", &private, &branch)
            .map_err(to_case_error)?;
        let reader = copy.open_reader()?;

        prop_assert_eq!(read_text(&reader, &branch)?, unsaved);
    }

    #[test]
    fn test_find_listed_worktree_property_a_linked_folder_shows_nothing(
        name in "[a-z]{1,8}",
        private_text in "[a-z]{1,20}-private",
    ) {
        let copy = create_project()?;
        let branch = format!("task/{name}");
        copy.git(&["branch", &branch])?;
        let worktree = check_out_beside(&copy, &branch)?;
        let private =
            add_private_folder(&copy, Disguise::OwnRepository, &private_text)?;
        replace_with_link(&worktree, &private)?;
        let reader = copy.open_reader()?;

        prop_assert!(is_private_file_missing(&reader, &branch));
        prop_assert_eq!(read_text(&reader, &branch)?, COMMITTED);
    }

    #[test]
    fn test_find_listed_worktree_property_the_persons_folder_is_shown(
        name in "[a-z]{1,8}",
        unsaved in "[a-z]{1,20}-unsaved",
    ) {
        let copy = create_project()?;
        let branch = format!("task/{name}");
        copy.git(&["switch", "--create", &branch])?;
        write_file(&copy.root, PROJECT_FILE, unsaved.as_bytes())?;
        let reader = RepositoryReader::open_own_folder(&copy.root)
            .map_err(to_case_error)?;

        prop_assert_eq!(read_text(&reader, &branch)?, unsaved);
    }
}
