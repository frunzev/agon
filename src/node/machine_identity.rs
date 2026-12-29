#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "macos")]
use std::path::Path;
#[cfg(target_os = "windows")]
use std::process::Command;

use orchestration_security::machine_fingerprints::fingerprint_machine;

use crate::node_configuration::MachineIdentityChoice;
#[cfg(target_os = "macos")]
use crate::reaper_safe_program::run_program;

#[cfg(target_os = "macos")]
const SYSTEM_VALUE_PROGRAM: &str = "/usr/sbin/sysctl";
#[cfg(target_os = "macos")]
const HARDWARE_ID_ARGUMENTS: [&str; 2] = ["-n", "kern.uuid"];
#[cfg(target_os = "macos")]
const ROOT_FOLDER: &str = "/";
#[cfg(target_os = "linux")]
const MACHINE_ID_FILE: &str = "/etc/machine-id";
#[cfg(target_os = "windows")]
const REGISTRY_PROGRAM: &str = "reg";
#[cfg(target_os = "windows")]
const MACHINE_ID_ARGUMENTS: [&str; 4] = [
    "query",
    r"HKLM\SOFTWARE\Microsoft\Cryptography",
    "/v",
    "MachineGuid",
];

pub(crate) fn find_machine_fingerprint(
    choice: &MachineIdentityChoice,
) -> Option<String> {
    let machine_id = match choice {
        MachineIdentityChoice::ThisMachine => read_machine_id()?,
        MachineIdentityChoice::Named(name) => name.clone(),
    };
    if machine_id.is_empty() {
        return None;
    }
    Some(fingerprint_machine(&machine_id))
}

#[cfg(target_os = "macos")]
fn read_machine_id() -> Option<String> {
    let arguments = HARDWARE_ID_ARGUMENTS.map(str::to_owned);
    let outcome = run_program(
        SYSTEM_VALUE_PROGRAM,
        &arguments,
        &[],
        Path::new(ROOT_FOLDER),
    )
    .ok()?;
    outcome
        .has_succeeded()
        .then(|| outcome.output.trim().to_owned())
}

#[cfg(target_os = "linux")]
fn read_machine_id() -> Option<String> {
    let machine_id = fs::read_to_string(MACHINE_ID_FILE).ok()?;
    Some(machine_id.trim().to_owned())
}

#[cfg(target_os = "windows")]
fn read_machine_id() -> Option<String> {
    let answer = Command::new(REGISTRY_PROGRAM)
        .args(MACHINE_ID_ARGUMENTS)
        .output()
        .ok()?;
    let listing = String::from_utf8(answer.stdout).ok()?;
    listing.split_whitespace().last().map(str::to_owned)
}

#[cfg(not(any(
    target_os = "macos",
    target_os = "linux",
    target_os = "windows"
)))]
fn read_machine_id() -> Option<String> {
    None
}
