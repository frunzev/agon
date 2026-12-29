use std::env;
use std::ffi::OsStr;
use std::io;
use std::path::Path;

use crate::bubblewrap_profile::BubblewrapProfile;
use crate::command_specification::CommandSpecification;
use crate::local_process_guard::{
    GuardProblem, LocalProcessGuard, SEARCH_PATH_VARIABLE, find_program,
    limit_access, resolve_folder_on_the_way, wrap_command,
};
use crate::protected_file_covers::find_covers_in_place;
use crate::workspace_mounts::WorkspaceMounts;

const BUBBLEWRAP_PROGRAM: &str = "bwrap";
const RELAY_PROGRAM: &str = "socat";
const SHELL: &str = "/bin/sh";
const SCRIPT_OPTION: &str = "-c";
const SCRIPT_NAME: &str = "agon-guard";
const PROXY_SOCKET_INSIDE: &str = "/run/agon-egress.sock";
// The sandbox has a network of its own, so the port of the proxy is opened
// again inside it and passed on through the socket of the proxy. The sandbox
// lasts as long as anything runs in it, so the relay ends with the program.
// The shell outlives the keys and signals meant for the program.
const RUN_BESIDE_RELAY: &str = "relay=$1 port=$2 socket=$3; shift 3; \
    trap : INT QUIT HUP TERM; \
    \"$relay\" \"TCP-LISTEN:$port,bind=127.0.0.1,reuseaddr,fork\" \
    \"UNIX-CONNECT:$socket\" < /dev/null > /dev/null 2>&1 & \
    \"$relay\" -u /dev/null \
    \"TCP:127.0.0.1:$port,retry=200,interval=0.05\" && \"$@\"; \
    ending=$?; kill $!; exit $ending";

pub fn guard_with_bubblewrap(
    command: &CommandSpecification,
    mounts: &WorkspaceMounts,
    guard: &LocalProcessGuard,
) -> Result<CommandSpecification, GuardProblem> {
    let own_search_path = env::var_os(SEARCH_PATH_VARIABLE);
    let own_search_path = own_search_path.unwrap_or_default();
    let mut profile = BubblewrapProfile::new();
    let program_path = limit_access(&mut profile, command, mounts, guard)?;
    let covers =
        find_covers_in_place(mounts, &guard.protected_files, &guard.home)
            .map_err(|problem| refuse_folder(&mounts.task_folder, problem))?;
    for cover in covers {
        profile.cover(&cover.covered_path, &cover.placeholder);
    }
    profile
        .cover_open_sockets()
        .map_err(|problem| refuse_folder(Path::new("/"), problem))?;
    if let Some(socket) = &guard.proxy_socket {
        profile.lay_over(socket, Path::new(PROXY_SOCKET_INSIDE));
    }

    let mut arguments = profile.into_arguments();
    if guard.proxy_socket.is_some() {
        let relay = find_text(RELAY_PROGRAM, &own_search_path)?;
        let port = guard.proxy_port.to_string();
        let start = [SHELL, SCRIPT_OPTION, RUN_BESIDE_RELAY, SCRIPT_NAME];
        arguments.extend(start.map(str::to_owned));
        arguments.extend([relay, port, PROXY_SOCKET_INSIDE.to_owned()]);
    }
    let program_path = resolve_folder_on_the_way(&program_path);
    arguments.push(program_path.display().to_string());
    let guarded = CommandSpecification {
        program: find_text(BUBBLEWRAP_PROGRAM, &own_search_path)?,
        arguments,
        ..command.clone()
    };
    Ok(wrap_command(guarded, command, guard.proxy_port))
}

fn find_text(
    program: &str,
    search_path: &OsStr,
) -> Result<String, GuardProblem> {
    let program_path = find_program(program, search_path)?;
    Ok(program_path.display().to_string())
}

fn refuse_folder(folder: &Path, problem: io::Error) -> GuardProblem {
    GuardProblem::FolderUnusable {
        folder: folder.display().to_string(),
        problem,
    }
}
