use std::env;
use std::ffi::OsStr;
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use agon_shared::git::PROTECTED_GIT_SETTINGS;
use agon_shared::policies::ProtectedFiles;
use agon_shared::processes::{
    CommandSpecification, GuardProblem, find_program, find_search_path,
};

#[cfg(not(target_os = "linux"))]
pub use self::guard_with_seatbelt as guard_local_process;
#[cfg(target_os = "linux")]
pub use super::bubblewrap_guard::guard_with_bubblewrap as guard_local_process;

use super::agent_home_files::{
    AgentHomeFiles, READABLE_TOOL_FILES, find_agent_home_files,
};
use super::guard_profile::{GuardProfile, resolve_if_present};
use super::seatbelt_profile::SeatbeltProfile;
use crate::agents::features::run_agent::{
    describe_protected_paths, seatbelt_hides_all,
};
use crate::agents::shared::{WorkspaceMounts, describe_proxy_variables};

pub const GUARDS_LOCAL_PROCESSES: bool =
    cfg!(any(target_os = "macos", target_os = "linux"));
const SEATBELT_PROGRAM: &str = "/usr/bin/sandbox-exec";
const PROGRAMS_FOLDER_NAME: &str = "bin";
const LIBRARIES_FOLDER_NAME: &str = "lib";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalProcessGuard {
    pub home: PathBuf,
    pub private_folders: Vec<PathBuf>,
    pub protected_files: ProtectedFiles,
    pub proxy_port: u16,
    pub proxy_socket: Option<PathBuf>,
}

#[must_use]
pub fn hides_from_local_processes(protected: &ProtectedFiles) -> bool {
    GUARDS_LOCAL_PROCESSES
        && (cfg!(target_os = "linux") || seatbelt_hides_all(protected))
}

pub fn guard_with_seatbelt(
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    guard: &LocalProcessGuard,
) -> Result<CommandSpecification, GuardProblem> {
    let mut profile = SeatbeltProfile::reaching_only(guard.proxy_port);
    let program_path = limit_access(&mut profile, command, mounts, guard)?;
    let task_folder = resolve_folder(&mounts.task_folder)?;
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
    let guarded = CommandSpecification {
        program: SEATBELT_PROGRAM.to_owned(),
        arguments,
        ..command.clone()
    };
    Ok(wrap_command(guarded, command, guard.proxy_port))
}

pub(crate) fn wrap_command(
    mut guarded: CommandSpecification,
    command: &CommandSpecification,
    proxy_port: u16,
) -> CommandSpecification {
    let proxy = SocketAddr::from((Ipv4Addr::LOCALHOST, proxy_port));
    guarded.arguments.extend(command.arguments.iter().cloned());
    guarded.environment.extend(describe_proxy_variables(proxy));
    guarded
}

pub(crate) fn limit_access(
    profile: &mut impl GuardProfile,
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    guard: &LocalProcessGuard,
) -> Result<PathBuf, GuardProblem> {
    let search_path = find_search_path(command);
    let program_path = find_program(&command.program, &search_path)?;
    let home = resolve_folder(&guard.home)?;

    profile.hide_folder(&home);
    for private_folder in &guard.private_folders {
        profile.hide_folder(&resolve_folder(private_folder)?);
    }
    let readable_tools =
        list_readable_tools(&home, &program_path, &search_path);
    for readable in readable_tools {
        profile.allow_reading(&readable);
    }
    allow_agent_files(profile, &home, command)?;
    let task_folder = resolve_folder(&mounts.task_folder)?;
    profile.allow_changing(&task_folder);
    profile.keep_in_place(&task_folder);
    for git_directory in &mounts.git_directories {
        let git_directory = resolve_folder(git_directory)?;
        profile.allow_changing(&git_directory);
        for settings_name in PROTECTED_GIT_SETTINGS {
            let settings = git_directory.join(settings_name);
            keep_settings(profile, &git_directory, &settings)?;
        }
    }
    Ok(program_path)
}

fn allow_agent_files(
    profile: &mut impl GuardProfile,
    home: &Path,
    command: &CommandSpecification,
) -> Result<(), GuardProblem> {
    let agent_files = find_agent_home_files(&command.program);
    match command.environment.get(agent_files.folder_variable) {
        Some(folder) => {
            let subscription_folder = resolve_if_present(Path::new(folder));
            allow_subscription_files(
                profile,
                home,
                &agent_files,
                &subscription_folder,
            )
        }
        None => allow_home_files(profile, home, &agent_files),
    }
}

fn allow_subscription_files(
    profile: &mut impl GuardProfile,
    home: &Path,
    agent_files: &AgentHomeFiles,
    subscription_folder: &Path,
) -> Result<(), GuardProblem> {
    for shared_folder in agent_files.shared_by_subscriptions {
        profile.allow_changing(&home.join(shared_folder));
    }
    profile.allow_changing(subscription_folder);
    for unchangeable in agent_files.unchangeable_in_subscription {
        let settings = subscription_folder.join(unchangeable);
        keep_settings(profile, subscription_folder, &settings)?;
    }
    Ok(())
}

fn allow_home_files(
    profile: &mut impl GuardProfile,
    home: &Path,
    agent_files: &AgentHomeFiles,
) -> Result<(), GuardProblem> {
    for own_folder in agent_files.own_folders {
        profile.allow_changing(&home.join(own_folder));
    }
    for beginning in agent_files.own_file_beginnings {
        profile.allow_changing_files_beginning(&home.join(beginning));
    }
    for unchangeable in agent_files.unchangeable {
        keep_settings(profile, home, &home.join(unchangeable))?;
    }
    Ok(())
}

fn keep_settings(
    profile: &mut impl GuardProfile,
    outermost_folder: &Path,
    settings: &Path,
) -> Result<(), GuardProblem> {
    let settings = resolve_folder_on_the_way(settings);
    profile.deny_changing(&settings)?;
    for folder in settings.ancestors().skip(1) {
        if folder == outermost_folder {
            break;
        }
        profile.keep_in_place(folder);
    }
    profile.keep_in_place(outermost_folder);
    Ok(())
}

pub(crate) fn resolve_folder_on_the_way(path: &Path) -> PathBuf {
    let folder = path.parent().map(resolve_if_present).unwrap_or_default();
    folder.join(path.file_name().unwrap_or_default())
}

fn list_readable_tools(
    home: &Path,
    program_path: &Path,
    search_path: &OsStr,
) -> Vec<PathBuf> {
    let mut readable = Vec::new();
    for tool_file in READABLE_TOOL_FILES {
        readable.push(home.join(tool_file));
    }
    for folder in env::split_paths(search_path) {
        if !folder.is_absolute() {
            continue;
        }
        let real_folder = resolve_if_present(&folder);
        if real_folder
            .file_name()
            .is_some_and(|name| name == PROGRAMS_FOLDER_NAME)
        {
            readable.push(real_folder.with_file_name(LIBRARIES_FOLDER_NAME));
        }
        readable.push(folder);
    }
    let resolved_program = resolve_if_present(program_path);
    if let Some(program_folder) = resolved_program.parent() {
        readable.push(program_folder.to_path_buf());
    }
    readable.retain(|path| !home.starts_with(resolve_if_present(path)));
    readable
}

fn resolve_folder(folder: &Path) -> Result<PathBuf, GuardProblem> {
    folder
        .canonicalize()
        .map_err(|problem| GuardProblem::FolderUnusable {
            folder: folder.display().to_string(),
            problem,
        })
}
