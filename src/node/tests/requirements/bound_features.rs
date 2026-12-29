use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::requirement_files::load_requirement_feature;

use crate::agent_choice_steps::AGENT_CHOICE_FEATURE;
use crate::approvals_steps::APPROVALS_FEATURE;
use crate::backups_steps::BACKUPS_FEATURE;
use crate::fleet_text::describe;
use crate::jobs_steps::JOBS_FEATURE;
use crate::machine_communication_steps::MACHINE_COMMUNICATION_FEATURE;
use crate::machine_roles_steps::MACHINE_ROLES_FEATURE;
use crate::main_agent_steps::MAIN_AGENT_FEATURE;
use crate::notifications_steps::NOTIFICATIONS_FEATURE;
use crate::pairing_link_steps::PAIRING_FEATURE;
use crate::project_files_steps::PROJECT_FILES_FEATURE;
use crate::runners_steps::RUNNERS_FEATURE;
use crate::secure_by_default_steps::SECURE_BY_DEFAULT_FEATURE;
use crate::skills_steps::SKILLS_FEATURE;
use crate::task_window_steps::TASK_WINDOW_FEATURE;
use crate::tasks_steps::TASKS_FEATURE;
use crate::terminal_steps::TERMINAL_FEATURE;
use crate::workflows_steps::WORKFLOWS_FEATURE;

pub const SERVER_TAG: &str = "@server";
pub const RUNNER_TAG: &str = "@runner";
pub const CLI_TAG: &str = "@cli";
const LINK_TAG: &str = "@link";
const DOORKEEPER_TAG: &str = "@doorkeeper";
const GUARD_TAG: &str = "@guard";
const DESKTOP_FEATURE: &str = "agon-on-the-desktop.feature";
const CHOOSE_DEVICES_FEATURE: &str = "choose_devices.feature";

pub const BOUND_FEATURE_TAGS: &[(&str, &str)] = &[
    (RUNNERS_FEATURE, SERVER_TAG),
    (MACHINE_ROLES_FEATURE, SERVER_TAG),
    (MACHINE_ROLES_FEATURE, RUNNER_TAG),
    (MACHINE_ROLES_FEATURE, CLI_TAG),
    (MACHINE_COMMUNICATION_FEATURE, SERVER_TAG),
    (MACHINE_COMMUNICATION_FEATURE, RUNNER_TAG),
    (MACHINE_COMMUNICATION_FEATURE, LINK_TAG),
    (MACHINE_COMMUNICATION_FEATURE, DOORKEEPER_TAG),
    (SECURE_BY_DEFAULT_FEATURE, SERVER_TAG),
    (SECURE_BY_DEFAULT_FEATURE, RUNNER_TAG),
    (WORKFLOWS_FEATURE, SERVER_TAG),
    (MAIN_AGENT_FEATURE, SERVER_TAG),
    (AGENT_CHOICE_FEATURE, SERVER_TAG),
    (AGENT_CHOICE_FEATURE, RUNNER_TAG),
    (TASKS_FEATURE, SERVER_TAG),
    (PROJECT_FILES_FEATURE, SERVER_TAG),
    (PROJECT_FILES_FEATURE, RUNNER_TAG),
    (TERMINAL_FEATURE, SERVER_TAG),
    (TERMINAL_FEATURE, RUNNER_TAG),
    (BACKUPS_FEATURE, SERVER_TAG),
    (APPROVALS_FEATURE, SERVER_TAG),
    (APPROVALS_FEATURE, RUNNER_TAG),
    (TASK_WINDOW_FEATURE, SERVER_TAG),
    (TASK_WINDOW_FEATURE, RUNNER_TAG),
    (NOTIFICATIONS_FEATURE, SERVER_TAG),
    (JOBS_FEATURE, SERVER_TAG),
    (SKILLS_FEATURE, SERVER_TAG),
    (SKILLS_FEATURE, RUNNER_TAG),
    (DESKTOP_FEATURE, GUARD_TAG),
    (PAIRING_FEATURE, SERVER_TAG),
];

pub const BOUND_RULES: &[(&str, &str, &str)] = &[
    (
        BACKUPS_FEATURE,
        CHOOSE_DEVICES_FEATURE,
        "A machine that keeps a backup stays in its workspaces",
    ),
    (
        MACHINE_COMMUNICATION_FEATURE,
        CHOOSE_DEVICES_FEATURE,
        "Only a member lets a device into a workspace",
    ),
    (
        MACHINE_ROLES_FEATURE,
        CHOOSE_DEVICES_FEATURE,
        "A workspace keeps a client that can open it, unless that client is \
         revoked",
    ),
    (
        MACHINE_ROLES_FEATURE,
        CHOOSE_DEVICES_FEATURE,
        "A user chooses which devices a workspace uses",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        CHOOSE_DEVICES_FEATURE,
        "A device that goes reads nothing that is written afterwards",
    ),
];

pub fn load_bound_rules(runner_file: &str) -> Result<Feature, String> {
    let mut feature =
        load_requirement_feature(runner_file).map_err(describe)?;
    for (runner, file, rule_name) in BOUND_RULES {
        if *runner == runner_file {
            let source = load_requirement_feature(file).map_err(describe)?;
            let rules = source.rules.into_iter();
            feature
                .rules
                .extend(rules.filter(|rule| rule.name == *rule_name));
        }
    }
    Ok(feature)
}
