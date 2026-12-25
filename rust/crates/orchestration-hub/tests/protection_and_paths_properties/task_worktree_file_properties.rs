use std::fs::{self, File, Permissions};
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::PathBuf;
use std::process::Command;

use orchestration_core::repository_files::FilePreview;
use orchestration_hub::file_previews::MAXIMUM_IMAGE_PREVIEW_BYTES;
use orchestration_hub::repository_reading::RepositoryReadError;
use proptest::prelude::*;

use crate::protection_and_paths_properties::hook_running::to_case_error;
use crate::protection_and_paths_properties::repository_copies::{
    CaseResult, FileTree, REPOSITORY_CASES, RepositoryCopy, any_file_tree,
    create_repository, write_file,
};

const PIPE_PROGRAM: &str = "mkfifo";
const NO_PERMISSIONS: u32 = 0o000;
const COMMITTED_FILE: &str = "committed.txt";
const OUTSIDE_FOLDER: &str = "outside";

#[derive(Debug)]
struct TaskCheckout {
    copy: RepositoryCopy,
    branch: String,
    worktree: PathBuf,
}

impl TaskCheckout {
    fn read(
        &self,
        path: &str,
    ) -> CaseResult<Result<FilePreview, RepositoryReadError>> {
        let reader = self.copy.open_reader()?;
        let read = reader.read_file(&self.branch, path);
        Ok(read.map(|file| file.preview))
    }

    fn outside_folder(&self) -> PathBuf {
        self.worktree.with_file_name(OUTSIDE_FOLDER)
    }
}

fn check_out_task(name: &str) -> CaseResult<TaskCheckout> {
    let copy = create_repository()?;
    let committed = format!("committed for {name}").into_bytes();
    let files = FileTree::from([(COMMITTED_FILE.to_owned(), committed)]);
    copy.commit_tree(&files)?;
    let branch = format!("task/{name}");
    let worktree = copy.root.with_file_name(format!("worktree-{name}"));
    let worktree_text = worktree.display().to_string();
    copy.git(&["worktree", "add", "-b", &branch, &worktree_text])?;
    Ok(TaskCheckout {
        copy,
        branch,
        worktree,
    })
}

fn is_not_found(read: &Result<FilePreview, RepositoryReadError>) -> bool {
    matches!(read, Err(RepositoryReadError::NotFound(_)))
}

fn text_preview(content: &[u8]) -> FilePreview {
    FilePreview::Text {
        text: String::from_utf8_lossy(content).into_owned(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REPOSITORY_CASES))]

    #[test]
    fn test_read_worktree_file_property_unsaved_work_is_shown(
        name in "[a-z]{1,8}",
        other_name in "[A-Z]{1,8}",
        files in any_file_tree(),
    ) {
        let checkout = check_out_task(&name)?;
        let other_branch = format!("task/other-{other_name}");
        let other_worktree = checkout.copy.root.with_file_name("other");
        let other_text = other_worktree.display().to_string();
        let adding = ["worktree", "add", "-b", &other_branch, &other_text];
        checkout.copy.git(&adding)?;
        for (path, content) in &files {
            write_file(&checkout.worktree, path, content)?;
            write_file(&other_worktree, path, b"another task")?;
        }

        for (path, content) in &files {
            let preview = checkout.read(path)?.map_err(to_case_error)?;
            prop_assert_eq!(preview, text_preview(content));
        }
    }

    #[test]
    fn test_read_worktree_file_property_folders_and_missing_files_are_refused(
        name in "[a-z]{1,8}",
        folder in "[a-z]{1,8}",
        missing in "[a-z]{1,8}\\.missing",
    ) {
        let checkout = check_out_task(&name)?;
        fs::create_dir(checkout.worktree.join(&folder))
            .map_err(to_case_error)?;

        let read_folder = checkout.read(&folder)?;
        let read_missing = checkout.read(&missing)?;
        let read_inside = checkout.read(&format!("{missing}/{folder}"))?;

        let is_folder =
            matches!(read_folder, Err(RepositoryReadError::NotAFile(_)));
        prop_assert!(is_folder);
        prop_assert!(is_not_found(&read_missing));
        prop_assert!(is_not_found(&read_inside));
    }

    #[test]
    fn test_read_worktree_file_property_git_data_is_never_shown(
        name in "[a-z]{1,8}",
        git_name in "\\.[gG][iI][tT]",
        inside in "(/[a-z]{1,8}){0,2}",
    ) {
        let checkout = check_out_task(&name)?;

        let read = checkout.read(&format!("{git_name}{inside}"))?;

        prop_assert!(is_not_found(&read));
    }

    #[test]
    fn test_read_worktree_file_property_links_lead_nowhere(
        name in "[a-z]{1,8}",
        link in "[a-z]{1,8}-link",
        secret in "[a-z]{1,20}",
    ) {
        let checkout = check_out_task(&name)?;
        let outside = checkout.outside_folder();
        fs::create_dir(&outside).map_err(to_case_error)?;
        write_file(&outside, "secret.txt", secret.as_bytes())?;
        symlink(&outside, checkout.worktree.join(&link))
            .map_err(to_case_error)?;

        let read_link = checkout.read(&link)?.map_err(to_case_error)?;
        let read_through = checkout.read(&format!("{link}/secret.txt"))?;

        prop_assert_eq!(read_link, FilePreview::Link);
        prop_assert!(is_not_found(&read_through));
    }

    #[test]
    fn test_read_worktree_file_property_huge_files_are_only_named(
        name in "[a-z]{1,8}",
        extra_length in 1_u64..1_000_000,
    ) {
        let checkout = check_out_task(&name)?;
        let huge_path = checkout.worktree.join("huge.bin");
        let huge_file = File::create(huge_path).map_err(to_case_error)?;
        huge_file
            .set_len(MAXIMUM_IMAGE_PREVIEW_BYTES + extra_length)
            .map_err(to_case_error)?;

        let preview = checkout.read("huge.bin")?.map_err(to_case_error)?;

        prop_assert_eq!(preview, FilePreview::TooLarge);
    }

    #[test]
    fn test_read_worktree_file_property_unreadable_entries_are_an_error(
        name in "[a-z]{1,8}",
        content in "[a-z]{0,20}",
    ) {
        let checkout = check_out_task(&name)?;
        let pipe_path = checkout.worktree.join("pipe");
        let made = Command::new(PIPE_PROGRAM)
            .arg(&pipe_path)
            .status()
            .map_err(to_case_error)?;
        prop_assert!(made.success());
        let locked_path = checkout.worktree.join("locked.txt");
        fs::write(&locked_path, content).map_err(to_case_error)?;
        let locked = Permissions::from_mode(NO_PERMISSIONS);
        fs::set_permissions(&locked_path, locked).map_err(to_case_error)?;

        let read_pipe = checkout.read("pipe")?;
        let read_locked = checkout.read("locked.txt")?;

        prop_assert!(is_not_found(&read_pipe));
        let is_failure =
            matches!(read_locked, Err(RepositoryReadError::ReadFile(_)));
        prop_assert!(is_failure);
    }

    #[test]
    fn test_find_listed_worktree_property_a_lost_worktree_shows_the_commit(
        name in "[a-z]{1,8}",
        unsaved in "[a-z]{1,20}",
    ) {
        let checkout = check_out_task(&name)?;
        write_file(&checkout.worktree, COMMITTED_FILE, unsaved.as_bytes())?;
        let while_open =
            checkout.read(COMMITTED_FILE)?.map_err(to_case_error)?;
        fs::remove_dir_all(&checkout.worktree).map_err(to_case_error)?;

        let afterwards =
            checkout.read(COMMITTED_FILE)?.map_err(to_case_error)?;

        let committed = format!("committed for {name}");
        prop_assert_eq!(while_open, text_preview(unsaved.as_bytes()));
        prop_assert_eq!(afterwards, text_preview(committed.as_bytes()));
    }
}
