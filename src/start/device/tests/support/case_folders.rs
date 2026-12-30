use std::fs;
use std::path::Path;

use proptest::test_runner::TestCaseError;
use tempfile::{Builder, TempDir};

use crate::support::property_failure::fail;

const TARGET_TEMPORARY_FOLDER: &str = env!("CARGO_TARGET_TMPDIR");
const UNFINISHED_FILE_SUFFIX: &str = ".incomplete";

pub fn create_case_folder_with_prefix(
    prefix: &str,
) -> Result<TempDir, TestCaseError> {
    fs::create_dir_all(TARGET_TEMPORARY_FOLDER).map_err(fail)?;
    Builder::new()
        .prefix(prefix)
        .tempdir_in(TARGET_TEMPORARY_FOLDER)
        .map_err(fail)
}

pub fn list_file_names(folder: &Path) -> Result<Vec<String>, TestCaseError> {
    let mut names = Vec::new();
    for entry in fs::read_dir(folder).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

pub fn list_unfinished_file_names(
    folder: &Path,
) -> Result<Vec<String>, TestCaseError> {
    let mut unfinished_names = Vec::new();
    for name in list_file_names(folder)? {
        if name.ends_with(UNFINISHED_FILE_SUFFIX) {
            unfinished_names.push(name);
        }
    }
    Ok(unfinished_names)
}

#[cfg(unix)]
pub fn read_permission_bits(path: &Path) -> Result<u32, TestCaseError> {
    use std::os::unix::fs::PermissionsExt;

    const PERMISSION_BITS: u32 = 0o777;
    let metadata = fs::metadata(path).map_err(fail)?;
    Ok(metadata.permissions().mode() & PERMISSION_BITS)
}
