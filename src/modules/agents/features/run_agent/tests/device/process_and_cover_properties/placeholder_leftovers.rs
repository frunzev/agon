use std::fs;
use std::path::Path;

use proptest::prelude::*;

use crate::support::process_and_cover_properties::target_folders::fail_with;

const LEFTOVER_TEXT: &str = "left behind";

pub fn write_leftover_files<'name>(
    folder: &Path,
    leftover_names: impl IntoIterator<Item = &'name String>,
) -> Result<(), TestCaseError> {
    fs::create_dir_all(folder).map_err(|problem| fail_with(&problem))?;
    for leftover_name in leftover_names {
        fs::write(folder.join(leftover_name), LEFTOVER_TEXT)
            .map_err(|problem| fail_with(&problem))?;
    }
    Ok(())
}
