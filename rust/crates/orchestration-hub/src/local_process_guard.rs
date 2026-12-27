use std::env;
use std::ffi::{OsStr, OsString};
use std::io;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use orchestration_core::protected_files::ProtectedFiles;
use thiserror::Error;

use crate::agent_home_files::{
    AgentHomeFiles, READABLE_TOOL_FILES, find_agent_home_files,
};
use crate::command_specification::CommandSpecification;
use crate::git_settings::PROTECTED_GIT_SETTINGS;
use crate::protected_path_expressions::describe_protected_paths;
use crate::proxy_variables::describe_proxy_variables;
use crate::seatbelt_profile::SeatbeltProfile;
use crate::workspace_mounts::WorkspaceMounts;

pub const GUARDS_LOCAL_PROCESSES: bool = cfg!(target_os = "macos");
const GUARD_PROGRAM: &str = "/usr/bin/sandbox-exec";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const PROGRAMS_FOLDER_NAME: &str = "bin";
const LIBRARIES_FOLDER_NAME: &str = "lib";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalProcessGuard {
    pub home: PathBuf,
    pub private_folders: Vec<PathBuf>,
    pub protected_files: ProtectedFiles,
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
    allow_agent_files(&mut profile, &home, command);
    let task_folder = resolve_folder(&mounts.task_folder)?;
    profile.allow_changing(&task_folder);
    profile.keep_in_place(&task_folder);
    for git_directory in &mounts.git_directories {
        let git_directory = resolve_folder(git_directory)?;
        profile.allow_changing(&git_directory);
        for settings_name in PROTECTED_GIT_SETTINGS {
            let settings = git_directory.join(settings_name);
            keep_settings(&mut profile, &git_directory, &settings);
        }
    }
    let protected_paths =
        describe_protected_paths(&guard.protected_files, &task_folder);
    for hidden_path in protected_paths.hidden_paths {
        profile.hide_matching_paths(&hidden_path);
    }
    for unmovable_folder in protected_paths.unmovable_folders {
        profile.keep_matching_folders_in_place(&unmovable_folder);
    }

    let mut arguments = profile.into_arguments();
    arguments.push(program_path.display().to_string());
    arguments.extend(command.arguments.iter().cloned());
    let mut environment = command.environment.clone();
    let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, guard.proxy_port));
    environment.extend(describe_proxy_variables(proxy));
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
    command: &CommandSpecification,
) {
    let agent_files = find_agent_home_files(&command.program);
    match command.environment.get(agent_files.folder_variable) {
        Some(folder) => {
            let subscription_folder = resolve_if_present(Path::new(folder));
            allow_subscription_files(
                profile,
                home,
                &agent_files,
                &subscription_folder,
            );
        }
        None => allow_home_files(profile, home, &agent_files),
    }
}

fn allow_subscription_files(
    profile: &mut SeatbeltProfile,
    home: &Path,
    agent_files: &AgentHomeFiles,
    subscription_folder: &Path,
) {
    for shared_folder in agent_files.shared_by_subscriptions {
        let shared_folder = resolve_if_present(&home.join(shared_folder));
        profile.allow_changing(&shared_folder);
    }
    profile.allow_changing(subscription_folder);
    for unchangeable in agent_files.unchangeable_in_subscription {
        let settings = subscription_folder.join(unchangeable);
        keep_settings(profile, subscription_folder, &settings);
    }
}

fn allow_home_files(
    profile: &mut SeatbeltProfile,
    home: &Path,
    agent_files: &AgentHomeFiles,
) {
    for own_folder in agent_files.own_folders {
        profile.allow_changing(&resolve_if_present(&home.join(own_folder)));
    }
    for beginning in agent_files.own_file_beginnings {
        profile.allow_changing_files_beginning(&home.join(beginning));
    }
    for unchangeable in agent_files.unchangeable {
        keep_settings(profile, home, &home.join(unchangeable));
    }
}

fn keep_settings(
    profile: &mut SeatbeltProfile,
    outermost_folder: &Path,
    settings: &Path,
) {
    let settings = resolve_folder_on_the_way(settings);
    profile.deny_changing(&settings);
    profile.deny_changing(&resolve_if_present(&settings));
    for folder in settings.ancestors().skip(1) {
        if folder == outermost_folder {
            break;
        }
        profile.keep_in_place(folder);
    }
    profile.keep_in_place(outermost_folder);
}

fn resolve_folder_on_the_way(path: &Path) -> PathBuf {
    let folder = path.parent().map(resolve_if_present).unwrap_or_default();
    folder.join(path.file_name().unwrap_or_default())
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
