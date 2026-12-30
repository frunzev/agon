use std::fmt::Display;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

use crate::answering::ServerError;

const TEMPORARY_EXTENSION: &str = "tmp";
#[cfg(unix)]
const PRIVATE_FILE_MODE: u32 = 0o600;

pub fn replace_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    let temporary_path = path.with_extension(TEMPORARY_EXTENSION);
    write_private_file(&temporary_path, contents)?;
    fs::rename(&temporary_path, path)
}

fn write_private_file(path: &Path, contents: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(PRIVATE_FILE_MODE);
    }
    let mut file = options.open(path)?;
    file.write_all(contents)?;
    file.sync_all()
}

#[must_use]
pub fn storage_error(problem: impl Display) -> ServerError {
    ServerError::Storage(problem.to_string())
}
