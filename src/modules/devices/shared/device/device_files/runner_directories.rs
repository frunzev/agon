use std::path::{Path, PathBuf};

use super::{
    DeviceFiles, REPOSITORY_CACHE_DIRECTORY_NAME, WORKTREES_DIRECTORY_NAME,
};

impl DeviceFiles {
    #[must_use]
    pub fn data_directory(&self) -> &Path {
        &self.data_directory
    }

    #[must_use]
    pub fn repository_cache_directory(&self) -> PathBuf {
        self.data_directory.join(REPOSITORY_CACHE_DIRECTORY_NAME)
    }

    #[must_use]
    pub fn worktrees_directory(&self) -> PathBuf {
        self.data_directory.join(WORKTREES_DIRECTORY_NAME)
    }
}
