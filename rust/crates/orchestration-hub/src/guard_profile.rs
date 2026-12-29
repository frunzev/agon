use std::path::{Path, PathBuf};

use crate::local_process_guard::GuardProblem;

pub(crate) trait GuardProfile {
    fn hide_folder(&mut self, folder: &Path);

    fn allow_reading(&mut self, path: &Path);

    fn allow_changing(&mut self, path: &Path);

    fn allow_changing_files_beginning(&mut self, path: &Path);

    fn deny_changing(&mut self, path: &Path) -> Result<(), GuardProblem>;

    fn keep_in_place(&mut self, folder: &Path);
}

pub(crate) fn resolve_if_present(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
