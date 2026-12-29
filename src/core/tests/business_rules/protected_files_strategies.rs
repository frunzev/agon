use std::path::Path;

use orchestration_core::protected_files::ProtectedFiles;
use proptest::collection::vec;
use proptest::prelude::*;

pub const ENV_FILE_NAME: &str = ".env";
pub const ENV_VARIANTS_PATTERN: &str = ".env.*";
const SAMPLE_HOME_FOLDER_NAME: &str = "home";

pub fn sample_home() -> String {
    let home_folder =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(SAMPLE_HOME_FOLDER_NAME);
    home_folder.display().to_string()
}

pub fn folder_name() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_-]{0,8}"
}

pub fn folder_path() -> impl Strategy<Value = String> {
    vec(folder_name(), 0..5).prop_map(|names| {
        let mut path = String::new();
        for name in names {
            path.push('/');
            path.push_str(&name);
        }
        path
    })
}

pub fn only_patterns(patterns: &[&str]) -> ProtectedFiles {
    ProtectedFiles {
        patterns: patterns.iter().map(ToString::to_string).collect(),
    }
}
