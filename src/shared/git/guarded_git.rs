use std::collections::BTreeMap;
use std::path::Path;

pub type GitEnvironment = BTreeMap<String, String>;
type GitSetting = (&'static str, &'static str);
type GitVariable = (&'static str, &'static str);

const GIT_FOLDER_VARIABLE: &str = "GIT_DIR";
const COMMON_FOLDER_VARIABLE: &str = "GIT_COMMON_DIR";
const NOBODY_IS_ASKED: [GitVariable; 5] = [
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_ASKPASS", ""),
    ("SSH_ASKPASS", "false"),
    ("SSH_ASKPASS_REQUIRE", "force"),
    ("GCM_INTERACTIVE", "0"),
];
const TRUE_COMMITS_ARE_READ: [GitVariable; 2] = [
    ("GIT_NO_REPLACE_OBJECTS", "1"),
    ("GIT_GRAFT_FILE", "/dev/null/none"),
];
const SETTING_COUNT_VARIABLE: &str = "GIT_CONFIG_COUNT";
const SETTING_NAME_PREFIX: &str = "GIT_CONFIG_KEY_";
const SETTING_CHOICE_PREFIX: &str = "GIT_CONFIG_VALUE_";
const NO_HOOKS: GitSetting = ("core.hooksPath", "/dev/null");
const GUARDED_SETTINGS: [GitSetting; 7] = [
    ("core.fsmonitor", "false"),
    ("submodule.recurse", "false"),
    ("fetch.recurseSubmodules", "false"),
    ("push.recurseSubmodules", "no"),
    ("push.followTags", "false"),
    ("maintenance.auto", "false"),
    ("core.commitGraph", "false"),
];

#[must_use]
pub fn guard_git() -> GitEnvironment {
    let mut settings = GUARDED_SETTINGS.to_vec();
    settings.push(NO_HOOKS);
    describe_settings(&settings)
}

#[must_use]
pub fn guard_git_push() -> GitEnvironment {
    describe_settings(&GUARDED_SETTINGS)
}

#[must_use]
pub fn name_git_folders(
    git_folder: &Path,
    clone_git_folder: &Path,
) -> GitEnvironment {
    BTreeMap::from([
        (
            GIT_FOLDER_VARIABLE.to_owned(),
            git_folder.display().to_string(),
        ),
        (
            COMMON_FOLDER_VARIABLE.to_owned(),
            clone_git_folder.display().to_string(),
        ),
    ])
}

fn describe_settings(settings: &[GitSetting]) -> GitEnvironment {
    let setting_count = settings.len().to_string();
    let mut environment =
        BTreeMap::from([(SETTING_COUNT_VARIABLE.to_owned(), setting_count)]);
    let variables = NOBODY_IS_ASKED.iter().chain(&TRUE_COMMITS_ARE_READ);
    for (variable, choice) in variables {
        environment.insert((*variable).to_owned(), (*choice).to_owned());
    }
    for (position, (name, choice)) in settings.iter().enumerate() {
        let name_variable = format!("{SETTING_NAME_PREFIX}{position}");
        let choice_variable = format!("{SETTING_CHOICE_PREFIX}{position}");
        environment.insert(name_variable, (*name).to_owned());
        environment.insert(choice_variable, (*choice).to_owned());
    }
    environment
}
