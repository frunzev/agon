use super::container_mounts::{memory_mount, volume_mount};
use super::login_volumes::LoginVolume;

pub const CONTAINER_LOGIN_DIRECTORY: &str = "/agon/login";
pub const CONTAINER_HOME_DIRECTORY: &str = "/agon/home";
const CLAUDE_HOME: &str = "CLAUDE_CONFIG_DIR=/agon/home/claude";
const CODEX_HOME: &str = "CODEX_HOME=/agon/home/codex";
const START_SCRIPT: &str = include_str!("start_in_container.sh");
const START_SCRIPT_NAME: &str = "agon";
const HARDWARE_DESCRIPTIONS: [&str; 6] = [
    "/sys/block",
    "/sys/bus",
    "/sys/class",
    "/sys/dev",
    "/sys/devices",
    "/sys/module",
];
const ENVIRONMENT_OPTION: &str = "--env";
const MOUNT_OPTION: &str = "--mount";

pub const LOCKED_DOWN: [&str; 10] = [
    "--pull",
    "never",
    "--log-driver",
    "none",
    "--cap-drop",
    "ALL",
    "--security-opt",
    "no-new-privileges",
    "--pids-limit",
    "4096",
];

#[must_use]
pub fn list_start_words() -> Vec<String> {
    ["sh", "-c", START_SCRIPT, START_SCRIPT_NAME]
        .map(str::to_owned)
        .to_vec()
}

#[must_use]
pub(crate) fn list_home_options(
    home_volume: &str,
    login: Option<&LoginVolume>,
) -> Vec<String> {
    let mut options = vec![
        MOUNT_OPTION.to_owned(),
        volume_mount(home_volume, CONTAINER_HOME_DIRECTORY),
    ];
    if let Some(login) = login {
        let mount =
            volume_mount(&login.volume_name(), CONTAINER_LOGIN_DIRECTORY);
        options.push(MOUNT_OPTION.to_owned());
        options.push(format!("{mount},readonly"));
    }
    for variable in [CLAUDE_HOME, CODEX_HOME] {
        options.push(ENVIRONMENT_OPTION.to_owned());
        options.push(variable.to_owned());
    }
    options
}

#[must_use]
pub(crate) fn list_hardware_covers() -> Vec<String> {
    let mut options = Vec::new();
    for description in HARDWARE_DESCRIPTIONS {
        options.push(MOUNT_OPTION.to_owned());
        options.push(memory_mount(description));
    }
    options
}
