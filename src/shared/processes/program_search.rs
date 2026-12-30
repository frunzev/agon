use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::PathBuf;

use thiserror::Error;

use super::command_specification::CommandSpecification;

pub const SEARCH_PATH_VARIABLE: &str = "PATH";

#[derive(Debug, Error)]
pub enum GuardProblem {
    #[error("could not start {0}: it is not installed on this computer")]
    ProgramMissing(String),
    #[error("could not protect the folder {folder}: {problem}")]
    FolderUnusable { folder: String, problem: io::Error },
    #[error("could not protect the settings {}: they are a link", .0.display())]
    DisguisedSettings(PathBuf),
}

#[must_use]
pub fn find_search_path(command: &CommandSpecification) -> OsString {
    match command.environment.get(SEARCH_PATH_VARIABLE) {
        Some(chosen_path) => OsString::from(chosen_path),
        None => env::var_os(SEARCH_PATH_VARIABLE).unwrap_or_default(),
    }
}

pub fn find_program(
    program: &str,
    search_path: &OsStr,
) -> Result<PathBuf, GuardProblem> {
    env::split_paths(search_path)
        .map(|folder| folder.join(program))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| GuardProblem::ProgramMissing(program.to_owned()))
}
