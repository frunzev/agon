use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};

use agon_shared::processes::{CommandSpecification, SEARCH_PATH_VARIABLE};
use sha2::{Digest, Sha256};

use super::kept_login::KeptLogin;

pub const ENGINE_PROGRAM: &str = "sbx";
const ENGINE_FOLDER_NAME: &str = "sbx";
const SHORT_FOLDER_NAME: &str = ".agon-sandboxes";
const SHORT_FOLDER_KEY_BYTES: usize = 4;
const LONGEST_STATE_FOLDER: usize = 59;
const NEVER_ASK: &str = "--no-input";
const HOME_VARIABLE: &str = "HOME";
const TIME_ZONE_VARIABLE: &str = "TZ";
pub(super) const NEUTRAL_TIME_ZONE: &str = "UTC";
const TERMINAL_VARIABLE: &str = "TERM";
const TERMINAL_KIND: &str = "xterm-256color";
#[cfg(unix)]
const USUAL_PROGRAM_FOLDERS: &str =
    ":/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";
#[cfg(not(unix))]
const USUAL_PROGRAM_FOLDERS: &str = "";
#[cfg(unix)]
const CLEAN_START_PROGRAM: &str = "/usr/bin/env";
#[cfg(unix)]
const WITHOUT_OTHER_VARIABLES: &str = "-i";
const STATE_FOLDER_NAME: &str = "state";
const OWN_FOLDERS: [(&str, &str); 4] = [
    ("XDG_STATE_HOME", STATE_FOLDER_NAME),
    ("XDG_CACHE_HOME", "cache"),
    ("XDG_CONFIG_HOME", "config"),
    ("XDG_RUNTIME_DIR", "run"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SandboxEngine {
    pub folder: PathBuf,
    pub search_path: Option<String>,
    pub image: String,
    pub login: Option<KeptLogin>,
}

impl SandboxEngine {
    #[must_use]
    pub fn of_runner(runner_data: &Path, image: String) -> Self {
        Self {
            folder: locate_engine_folder(
                runner_data,
                env::home_dir().as_deref(),
            ),
            search_path: None,
            image,
            login: None,
        }
    }

    #[must_use]
    pub fn list_own_folders(&self) -> Vec<PathBuf> {
        let mut folders = vec![self.folder.clone()];
        for (_variable, name) in OWN_FOLDERS {
            folders.push(self.folder.join(name));
        }
        folders
    }

    #[must_use]
    pub fn find_search_path(&self) -> String {
        let search_path = self.search_path.clone().unwrap_or_else(|| {
            env::var(SEARCH_PATH_VARIABLE).unwrap_or_default()
        });
        search_path + USUAL_PROGRAM_FOLDERS
    }

    #[must_use]
    pub fn describe_command(
        &self,
        arguments: &[String],
    ) -> CommandSpecification {
        let mut own_arguments = vec![NEVER_ASK.to_owned()];
        own_arguments.extend(arguments.iter().cloned());
        start_with_nothing_else(CommandSpecification {
            program: ENGINE_PROGRAM.to_owned(),
            arguments: own_arguments,
            environment: self.describe_environment(),
            working_directory: Some(self.folder.clone()),
        })
    }

    fn describe_environment(&self) -> BTreeMap<String, String> {
        let mut environment = BTreeMap::from([
            (HOME_VARIABLE.to_owned(), describe_path(&self.folder)),
            (TIME_ZONE_VARIABLE.to_owned(), NEUTRAL_TIME_ZONE.to_owned()),
            (TERMINAL_VARIABLE.to_owned(), TERMINAL_KIND.to_owned()),
            (SEARCH_PATH_VARIABLE.to_owned(), self.find_search_path()),
        ]);
        for (variable, name) in OWN_FOLDERS {
            let folder = describe_path(&self.folder.join(name));
            environment.insert(variable.to_owned(), folder);
        }
        environment
    }
}

#[must_use]
pub fn locate_engine_folder(
    runner_data: &Path,
    home: Option<&Path>,
) -> PathBuf {
    let own_folder = runner_data.join(ENGINE_FOLDER_NAME);
    let state_folder = own_folder.join(STATE_FOLDER_NAME);
    let is_short = state_folder.as_os_str().len() <= LONGEST_STATE_FOLDER;
    match home {
        Some(home) if !is_short => {
            let own_name = own_folder.as_os_str().as_encoded_bytes();
            let digest = Sha256::digest(own_name);
            let folder_key = hex::encode(&digest[..SHORT_FOLDER_KEY_BYTES]);
            home.join(SHORT_FOLDER_NAME).join(folder_key)
        }
        _ => own_folder,
    }
}

#[cfg(unix)]
fn start_with_nothing_else(
    command: CommandSpecification,
) -> CommandSpecification {
    let mut arguments = vec![WITHOUT_OTHER_VARIABLES.to_owned()];
    for (name, value) in command.environment {
        arguments.push(format!("{name}={value}"));
    }
    arguments.push(command.program);
    arguments.extend(command.arguments);
    CommandSpecification {
        program: CLEAN_START_PROGRAM.to_owned(),
        arguments,
        environment: BTreeMap::new(),
        working_directory: command.working_directory,
    }
}

#[cfg(not(unix))]
fn start_with_nothing_else(
    command: CommandSpecification,
) -> CommandSpecification {
    command
}

fn describe_path(path: &Path) -> String {
    path.display().to_string()
}
