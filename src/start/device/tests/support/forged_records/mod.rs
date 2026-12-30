use std::fs;
use std::io;
use std::path::Path;

pub fn forge_worktree_record(
    git_folder: &Path,
    record_name: &str,
    named_folder: &Path,
    branch: &str,
) -> io::Result<()> {
    let record = git_folder.join("worktrees").join(record_name);
    fs::create_dir_all(&record)?;
    let pointer = format!("{}/.git\n", named_folder.display());
    fs::write(record.join("gitdir"), pointer)?;
    fs::write(record.join("commondir"), "../..\n")?;
    fs::write(record.join("HEAD"), format!("ref: refs/heads/{branch}\n"))
}
