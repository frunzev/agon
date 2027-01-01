use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::requirement_files::load_requirement_feature;

use crate::support::error_description::describe;

pub const AGENT_CHOICE_FEATURE: &str = "choose_agent.feature";
pub const APPROVALS_FEATURE: &str = "approve_request.feature";
pub const BACKUPS_FEATURE: &str = "keep_backup.feature";
pub const CONFIRM_WORK_FEATURE: &str = "confirm_work.feature";
pub const JOBS_FEATURE: &str = "repeat_as_job.feature";
pub const MACHINE_COMMUNICATION_FEATURE: &str = "connect_devices.feature";
pub const MACHINE_ROLES_FEATURE: &str = "change_role.feature";
pub const MAIN_AGENT_FEATURE: &str = "talk_with_agon.feature";
pub const NOTIFICATIONS_FEATURE: &str = "notifications.feature";
pub const PAIRING_FEATURE: &str = "pair_device.feature";
pub const PROJECT_FILES_FEATURE: &str = "browse_files.feature";
pub const RULES_FEATURE: &str = "edit_rules.feature";
pub const RUN_AGENT_FEATURE: &str = "run_agent.feature";
pub const SECURE_BY_DEFAULT_FEATURE: &str = "secure-by-default.feature";
pub const SKILLS_FEATURE: &str = "edit_skills.feature";
pub const TASK_WINDOW_FEATURE: &str = "run_task.feature";
pub const TASKS_FEATURE: &str = "start_task.feature";
pub const TERMINAL_FEATURE: &str = "use_terminal.feature";
pub const WORKFLOWS_FEATURE: &str = "design_workflow.feature";

pub const SERVER_TAG: &str = "@server";
pub const RUNNER_TAG: &str = "@runner";
pub const CLI_TAG: &str = "@cli";
const LINK_TAG: &str = "@link";
const DOORKEEPER_TAG: &str = "@doorkeeper";
const GUARD_TAG: &str = "@guard";
const CHOOSE_DEVICES_FEATURE: &str = "choose_devices.feature";
const CONNECT_AGENT_FEATURE: &str = "connect_agent.feature";
const PUSH_CHANGES_FEATURE: &str = "push_changes.feature";
const REVOKE_DEVICE_FEATURE: &str = "revoke_device.feature";
const SIGN_WORKFLOW_FEATURE: &str = "sign_workflow.feature";

pub const BOUND_FEATURE_TAGS: &[(&str, &str)] = &[
    (RUN_AGENT_FEATURE, SERVER_TAG),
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
    (CONFIRM_WORK_FEATURE, RUNNER_TAG),
    (TASK_WINDOW_FEATURE, SERVER_TAG),
    (TASK_WINDOW_FEATURE, RUNNER_TAG),
    (NOTIFICATIONS_FEATURE, SERVER_TAG),
    (JOBS_FEATURE, SERVER_TAG),
    (RULES_FEATURE, RUNNER_TAG),
    (SKILLS_FEATURE, SERVER_TAG),
    (SKILLS_FEATURE, RUNNER_TAG),
    (RUN_AGENT_FEATURE, GUARD_TAG),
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
    (
        AGENT_CHOICE_FEATURE,
        CONNECT_AGENT_FEATURE,
        "A user sees which agents are added and adds the others",
    ),
    (
        AGENT_CHOICE_FEATURE,
        CONNECT_AGENT_FEATURE,
        "A user can add several subscriptions of the same agent",
    ),
    (
        AGENT_CHOICE_FEATURE,
        CONNECT_AGENT_FEATURE,
        "With the sandbox on, agents and their logins exist only inside it",
    ),
    (
        APPROVALS_FEATURE,
        PUSH_CHANGES_FEATURE,
        "Agents push only to the repos they may push to",
    ),
    (
        APPROVALS_FEATURE,
        PUSH_CHANGES_FEATURE,
        "A push takes only the commits the user saw",
    ),
    (
        APPROVALS_FEATURE,
        PUSH_CHANGES_FEATURE,
        "A push reaches the branch that the user has open",
    ),
    (
        RUN_AGENT_FEATURE,
        PAIRING_FEATURE,
        "A user can connect many runners",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "Many tasks run at the same time on many runners",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "Data is saved on the app server",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "When a runner dies, its agent's work continues on another runner",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "Work saved for a lost step is never dropped",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "A new file that is hidden from agents stays out of the commits",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "A user decides which work a runner takes",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "The place a task needs decides which runner takes it",
    ),
    (
        RUN_AGENT_FEATURE,
        TASK_WINDOW_FEATURE,
        "A task that its computer cannot run says so",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        RUN_AGENT_FEATURE,
        "An agent in the sandbox reaches only the allowed hosts",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        RUN_AGENT_FEATURE,
        "An agent in the sandbox sees nothing of the computer",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        RUN_AGENT_FEATURE,
        "Work from the sandbox never costs a person a file",
    ),
    (
        JOBS_FEATURE,
        REVOKE_DEVICE_FEATURE,
        "Work of a revoked device stops",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        REVOKE_DEVICE_FEATURE,
        "A device that goes reads nothing that is written afterwards",
    ),
    (
        SECURE_BY_DEFAULT_FEATURE,
        REVOKE_DEVICE_FEATURE,
        "A device revokes no device that opens more workspaces than itself",
    ),
    (
        WORKFLOWS_FEATURE,
        SIGN_WORKFLOW_FEATURE,
        "A changed workflow runs as it was last signed",
    ),
    (
        WORKFLOWS_FEATURE,
        SIGN_WORKFLOW_FEATURE,
        "A changed workflow waits on Approvals until the user signs it",
    ),
    (
        WORKFLOWS_FEATURE,
        SIGN_WORKFLOW_FEATURE,
        "A workflow is signed and started as its page shows it",
    ),
];

pub fn is_run_elsewhere(file_name: &str, rule_name: &str) -> bool {
    BOUND_RULES
        .iter()
        .any(|(_, file, rule)| *file == file_name && *rule == rule_name)
}

pub fn load_bound_rules(runner_file: &str) -> Result<Feature, String> {
    let mut feature =
        load_requirement_feature(runner_file).map_err(describe)?;
    feature
        .rules
        .retain(|rule| !is_run_elsewhere(runner_file, &rule.name));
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
