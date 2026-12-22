use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use orchestration_core::identifiers::TaskId;

use crate::hub_files_and_terminal_properties::held_folders::{
    FolderResult, HeldFolders, create_held_folders, create_task_folder,
    task_folder_name,
};

const OUTSIDE_FOLDER_NAME: &str = "outside";

pub struct LinkedTaskFolder {
    pub folders: HeldFolders,
    pub outside: PathBuf,
    pub link: PathBuf,
}

pub fn link_task_folder_to_outside(
    slug: &str,
    task_id: TaskId,
) -> FolderResult<LinkedTaskFolder> {
    let folders = create_held_folders()?;
    let outside =
        create_task_folder(folders.temporary.path(), OUTSIDE_FOLDER_NAME)?;
    let worktrees_root = &folders.roots.worktrees_root;
    fs::create_dir_all(worktrees_root)?;
    let link = worktrees_root.join(task_folder_name(slug, task_id));
    symlink(&outside, &link)?;
    Ok(LinkedTaskFolder {
        folders,
        outside,
        link,
    })
}
