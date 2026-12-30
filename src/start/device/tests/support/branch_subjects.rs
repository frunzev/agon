use std::path::Path;

use crate::support::git_origin::run_git;

pub fn read_branch_subject(
    origin: &Path,
    branch: &str,
) -> Result<String, String> {
    run_git(origin, &["log", "-1", "--format=%s", branch])
}
