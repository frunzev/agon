use orchestration_requirements::feature_model::Feature;

use crate::agent_choice_steps::AGENT_CHOICE_FEATURE;
use crate::machine_communication_steps::MACHINE_COMMUNICATION_FEATURE;
use crate::machine_roles_steps::MACHINE_ROLES_FEATURE;
use crate::main_agent_steps::MAIN_AGENT_FEATURE;
use crate::runners_steps::RUNNERS_FEATURE;
use crate::secure_by_default_steps::SECURE_BY_DEFAULT_FEATURE;
use crate::tasks_steps::TASKS_FEATURE;
use crate::workflows_steps::WORKFLOWS_FEATURE;

pub const SERVER_TAG: &str = "@server";
pub const RUNNER_TAG: &str = "@runner";
pub const CLI_TAG: &str = "@cli";

pub const BOUND_FEATURE_TAGS: &[(&str, &str)] = &[
    (RUNNERS_FEATURE, SERVER_TAG),
    (MACHINE_ROLES_FEATURE, SERVER_TAG),
    (MACHINE_ROLES_FEATURE, RUNNER_TAG),
    (MACHINE_ROLES_FEATURE, CLI_TAG),
    (MACHINE_COMMUNICATION_FEATURE, SERVER_TAG),
    (MACHINE_COMMUNICATION_FEATURE, RUNNER_TAG),
    (SECURE_BY_DEFAULT_FEATURE, RUNNER_TAG),
    (WORKFLOWS_FEATURE, SERVER_TAG),
    (MAIN_AGENT_FEATURE, SERVER_TAG),
    (AGENT_CHOICE_FEATURE, SERVER_TAG),
    (AGENT_CHOICE_FEATURE, RUNNER_TAG),
    (TASKS_FEATURE, SERVER_TAG),
    (TASKS_FEATURE, RUNNER_TAG),
];

pub const NOT_YET_BUILT_SCENARIOS: &[(&str, &str)] = &[
    (
        SECURE_BY_DEFAULT_FEATURE,
        "The app creates and keeps every key by itself",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        "A new runner starts with every protection on",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        "Each run gets a short-lived token by itself",
    ),
    (
        MACHINE_COMMUNICATION_FEATURE,
        "A machine with secure hardware but a plain file key is refused",
    ),
    (
        MACHINE_COMMUNICATION_FEATURE,
        "A machine without secure hardware pairs with a file key",
    ),
];

pub const NOT_YET_BOUND_FEATURES: &[&str] = &[
    "approvals.feature",
    "backups.feature",
    "hidden-files.feature",
    "jobs.feature",
    "notifications.feature",
    "project-files.feature",
    "projects.feature",
    "skills.feature",
    "task-window.feature",
    "terminal.feature",
];

pub fn is_scenario_built(file_name: &str, scenario_name: &str) -> bool {
    !NOT_YET_BUILT_SCENARIOS.contains(&(file_name, scenario_name))
}

pub fn keep_built_scenarios(file_name: &str, mut feature: Feature) -> Feature {
    for rule in &mut feature.rules {
        rule.scenarios
            .retain(|scenario| is_scenario_built(file_name, &scenario.name));
    }
    feature
}
