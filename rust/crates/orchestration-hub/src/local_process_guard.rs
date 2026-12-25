use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::path::{Path, PathBuf};

use thiserror::Error;

use crate::agent_home_files::{READABLE_TOOL_FILES, find_agent_home_files};
use crate::command_specification::CommandSpecification;
use crate::seatbelt_profile::SeatbeltProfile;
use crate::workspace_mounts::WorkspaceMounts;

pub const GUARDS_LOCAL_PROCESSES: bool = cfg!(target_os = "macos");
const GUARD_PROGRAM: &str = "/usr/bin/sandbox-exec";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const PROGRAMS_FOLDER_NAME: &str = "bin";
const LIBRARIES_FOLDER_NAME: &str = "lib";
const UNCHANGEABLE_GIT_FILES: [&str; 2] = ["hooks", "config"];
const PROXY_VARIABLES: [&str; 6] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalProcessGuard {
    pub home: PathBuf,
    pub private_folders: Vec<PathBuf>,
    pub proxy_port: u16,
}

#[derive(Debug, Error)]
pub enum GuardProblem {
    #[error("could not start {0}: it is not installed on this computer")]
    ProgramMissing(String),
    #[error("could not protect the folder {folder}: {problem}")]
    FolderUnusable { folder: String, problem: io::Error },
}

pub fn guard_local_process(
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    guard: &LocalProcessGuard,
) -> Result<CommandSpecification, GuardProblem> {
    let search_path = find_search_path(command);
    let program_path = find_program(&command.program, &search_path)?;
    let home = resolve_folder(&guard.home)?;
    let mut profile = SeatbeltProfile::reaching_only(guard.proxy_port);

    profile.hide_folder(&home);
    for private_folder in &guard.private_folders {
        profile.hide_folder(&resolve_folder(private_folder)?);
    }
    let readable_tools =
        list_readable_tools(&home, &program_path, &search_path);
    for readable in readable_tools {
        profile.allow_reading(&readable);
    }
    allow_agent_files(&mut profile, &home, &command.program);
    profile.allow_changing(&resolve_folder(&mounts.task_folder)?);
    for git_directory in &mounts.git_directories {
        let git_directory = resolve_folder(git_directory)?;
        profile.allow_changing(&git_directory);
        for unchangeable in UNCHANGEABLE_GIT_FILES {
            profile.deny_changing(&git_directory.join(unchangeable));
        }
    }

    let mut arguments = profile.into_arguments();
    arguments.push(program_path.display().to_string());
    arguments.extend(command.arguments.iter().cloned());
    let mut environment = command.environment.clone();
    let proxy_address = format!("http://127.0.0.1:{}", guard.proxy_port);
    for variable in PROXY_VARIABLES {
        environment.insert(variable.to_owned(), proxy_address.clone());
    }
    Ok(CommandSpecification {
        program: GUARD_PROGRAM.to_owned(),
        arguments,
        environment,
        working_directory: command.working_directory.clone(),
    })
}

fn allow_agent_files(
    profile: &mut SeatbeltProfile,
    home: &Path,
    program: &str,
) {
    let agent_files = find_agent_home_files(program);
    for own_folder in agent_files.own_folders {
        profile.allow_changing(&resolve_if_present(&home.join(own_folder)));
    }
    for beginning in agent_files.own_file_beginnings {
        profile.allow_changing_files_beginning(&home.join(beginning));
    }
    for unchangeable in agent_files.unchangeable {
        profile.deny_changing(&resolve_if_present(&home.join(unchangeable)));
    }
}

fn find_search_path(command: &CommandSpecification) -> OsString {
    match command.environment.get(SEARCH_PATH_VARIABLE) {
        Some(chosen_path) => OsString::from(chosen_path),
        None => env::var_os(SEARCH_PATH_VARIABLE).unwrap_or_default(),
    }
}

fn list_readable_tools(
    home: &Path,
    program_path: &Path,
    search_path: &OsStr,
) -> Vec<PathBuf> {
    let mut readable = Vec::new();
    for tool_file in READABLE_TOOL_FILES {
        readable.push(resolve_if_present(&home.join(tool_file)));
    }
    for folder in list_program_folders(search_path) {
        if folder
            .file_name()
            .is_some_and(|name| name == PROGRAMS_FOLDER_NAME)
        {
            readable.push(folder.with_file_name(LIBRARIES_FOLDER_NAME));
        }
        readable.push(folder);
    }
    let resolved_program = resolve_if_present(program_path);
    if let Some(program_folder) = resolved_program.parent() {
        readable.push(program_folder.to_path_buf());
    }
    readable.retain(|path| !home.starts_with(path));
    readable
}

fn list_program_folders(search_path: &OsStr) -> Vec<PathBuf> {
    let mut folders = Vec::new();
    for folder in env::split_paths(search_path) {
        if folder.is_absolute() {
            folders.push(resolve_if_present(&folder));
        }
    }
    folders
}

fn find_program(
    program: &str,
    search_path: &OsStr,
) -> Result<PathBuf, GuardProblem> {
    env::split_paths(search_path)
        .map(|folder| folder.join(program))
        .find(|candidate| candidate.is_file())
        .ok_or_else(|| GuardProblem::ProgramMissing(program.to_owned()))
}

fn resolve_folder(folder: &Path) -> Result<PathBuf, GuardProblem> {
    folder
        .canonicalize()
        .map_err(|problem| GuardProblem::FolderUnusable {
            folder: folder.display().to_string(),
            problem,
        })
}

fn resolve_if_present(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}
