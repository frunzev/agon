use orchestration_requirements::feature_model::Feature;

use crate::machine_communication_steps::MACHINE_COMMUNICATION_FEATURE;
use crate::machine_roles_steps::MACHINE_ROLES_FEATURE;
use crate::runners_steps::RUNNERS_FEATURE;
use crate::secure_by_default_steps::SECURE_BY_DEFAULT_FEATURE;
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
    (SECURE_BY_DEFAULT_FEATURE, SERVER_TAG),
    (WORKFLOWS_FEATURE, SERVER_TAG),
];

pub const NOT_YET_BOUND_RULES: &[(&str, &str)] = &[];

pub const NOT_YET_BOUND_FEATURES: &[&str] = &[
    "approvals.feature",
    "backups.feature",
    "jobs.feature",
    "notifications.feature",
    "project-files.feature",
    "skills.feature",
    "task-window.feature",
    "terminal.feature",
];

pub fn is_rule_bound(file_name: &str, rule_name: &str) -> bool {
    !NOT_YET_BOUND_RULES.contains(&(file_name, rule_name))
}

pub fn keep_bound_rules(file_name: &str, feature: Feature) -> Feature {
    let mut bound_rules = Vec::new();
    for rule in feature.rules {
        if is_rule_bound(file_name, &rule.name) {
            bound_rules.push(rule);
        }
    }
    Feature {
        rules: bound_rules,
        ..feature
    }
}
