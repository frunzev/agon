use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::support::hub_files_and_terminal_properties::held_folders::to_case_error;
use crate::support::text_and_worktree_properties::worktree_folders::CaseResult;

const READ_ONLY_MODE: u32 = 0o500;
const WRITABLE_MODE: u32 = 0o700;
const KEPT_FILE_NAME: &str = "kept.txt";

pub struct LockedFolder {
    folder: PathBuf,
}

impl LockedFolder {
    pub fn create(folder: &Path) -> CaseResult<Self> {
        fs::create_dir_all(folder).map_err(to_case_error)?;
        fs::write(folder.join(KEPT_FILE_NAME), KEPT_FILE_NAME)
            .map_err(to_case_error)?;
        fs::set_permissions(folder, Permissions::from_mode(READ_ONLY_MODE))
            .map_err(to_case_error)?;
        Ok(Self {
            folder: folder.to_path_buf(),
        })
    }

    pub fn still_holds_its_file(&self) -> bool {
        self.folder.join(KEPT_FILE_NAME).is_file()
    }
}

impl Drop for LockedFolder {
    fn drop(&mut self) {
        let writable = Permissions::from_mode(WRITABLE_MODE);
        let _temporary_folder_cleanup_reports_it =
            fs::set_permissions(&self.folder, writable);
    }
}
