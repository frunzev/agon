use std::collections::BTreeMap;

use crate::command_specification::CommandSpecification;

const MAC_PROGRAM: &str = "/usr/bin/caffeinate";
const PREVENT_IDLE_SLEEP_OPTION: &str = "-i";
const END_WITH_PROCESS_OPTION: &str = "-w";

const LINUX_PROGRAM: &str = "/usr/bin/systemd-inhibit";
const LINUX_ARGUMENTS: [&str; 5] = [
    "--what=idle",
    "--who=Agon",
    "--why=Agent runs are in progress",
    "--mode=block",
    "/bin/cat",
];

const WINDOWS_PROGRAM: &str = "powershell.exe";
const WINDOWS_ARGUMENTS: [&str; 6] = [
    "-NoProfile",
    "-NonInteractive",
    "-WindowStyle",
    "Hidden",
    "-Command",
    "$power = Add-Type -PassThru -Namespace Agon -Name Power \
     -MemberDefinition '[DllImport(\"kernel32.dll\")] \
     public static extern uint SetThreadExecutionState(uint state);'; \
     $power::SetThreadExecutionState([uint32]2147483649); \
     [Console]::In.ReadToEnd()",
];

#[cfg(target_os = "macos")]
pub(crate) const THIS_SYSTEM: OperatingSystem = OperatingSystem::MacOs;
#[cfg(target_os = "windows")]
pub(crate) const THIS_SYSTEM: OperatingSystem = OperatingSystem::Windows;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub(crate) const THIS_SYSTEM: OperatingSystem = OperatingSystem::Linux;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatingSystem {
    MacOs,
    Linux,
    Windows,
}

#[must_use]
pub fn describe_keep_awake_command(
    system: OperatingSystem,
    guarded_process_id: u32,
) -> CommandSpecification {
    match system {
        OperatingSystem::MacOs => {
            let process_id = guarded_process_id.to_string();
            let arguments = [
                PREVENT_IDLE_SLEEP_OPTION,
                END_WITH_PROCESS_OPTION,
                &process_id,
            ];
            build_command(MAC_PROGRAM, &arguments)
        }
        OperatingSystem::Linux => {
            build_command(LINUX_PROGRAM, &LINUX_ARGUMENTS)
        }
        OperatingSystem::Windows => {
            build_command(WINDOWS_PROGRAM, &WINDOWS_ARGUMENTS)
        }
    }
}

fn build_command(program: &str, arguments: &[&str]) -> CommandSpecification {
    CommandSpecification {
        program: program.to_owned(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment: BTreeMap::new(),
        working_directory: None,
    }
}
