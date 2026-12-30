use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

const RUNNABLE: u32 = 0o755;

pub fn plant_program(program: &Path, marker: &Path) -> io::Result<()> {
    if let Some(folder) = program.parent() {
        fs::create_dir_all(folder)?;
    }
    let script = format!("#!/bin/sh\n: > '{}'\ncat\n", marker.display());
    fs::write(program, script)?;
    fs::set_permissions(program, Permissions::from_mode(RUNNABLE))
}

pub fn plant_link(git_file: &Path, outside_file: &Path) -> io::Result<()> {
    if git_file.exists() {
        fs::remove_file(git_file)?;
    }
    symlink(outside_file, git_file)
}
