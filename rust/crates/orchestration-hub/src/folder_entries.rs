use std::fs::{self, DirEntry};
use std::io;
use std::path::Path;

pub(crate) fn list_folder_entries(folder: &Path) -> io::Result<Vec<DirEntry>> {
    let folder_entries = match fs::read_dir(folder) {
        Ok(folder_entries) => folder_entries,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            return Ok(Vec::new());
        }
        Err(problem) => return Err(problem),
    };
    folder_entries.collect()
}
