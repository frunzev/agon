use std::path::Path;

use crate::support::git_origin::run_git;

pub fn list_committed_files(folder: &Path) -> Result<Vec<String>, String> {
    let listed = run_git(folder, &["ls-tree", "-r", "--name-only", "HEAD"])?;
    let mut committed_files = Vec::new();
    for file_name in listed.lines() {
        committed_files.push(file_name.to_owned());
    }
    Ok(committed_files)
}
