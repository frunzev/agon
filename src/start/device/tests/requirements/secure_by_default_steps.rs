use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use crate::key_share_steps::KEY_SHARE_STEPS;
use crate::outdated_key_steps::OUTDATED_KEY_STEPS;
use crate::secret_log_steps::SECRET_LOG_STEPS;
use crate::support::error_description::describe;
use crate::support::requirements::agent_site_steps::AGENT_SITE_STEPS;
pub use crate::support::requirements::bound_features::SECURE_BY_DEFAULT_FEATURE;
use crate::support::requirements::bound_features::{
    RUNNER_TAG, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::key_change_steps::KEY_CHANGE_STEPS;
use crate::support::requirements::key_keeping_steps::KEY_KEEPING_STEPS;
use crate::support::requirements::protection_steps::PROTECTION_STEPS;
use crate::support::requirements::revoking_right_steps::REVOKING_RIGHT_STEPS;
use crate::support::requirements::run_token_steps::RUN_TOKEN_STEPS;
use crate::support::requirements::sandbox_escape_steps::SANDBOX_ESCAPE_STEPS;
use crate::support::requirements::sandbox_limit_steps::SANDBOX_LIMIT_STEPS;
use crate::support::requirements::sandbox_return_steps::SANDBOX_RETURN_STEPS;
use crate::support::requirements::sandbox_secret_steps::SANDBOX_SECRET_STEPS;
use crate::support::requirements::sandbox_view_steps::SANDBOX_VIEW_STEPS;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::requirements::setup_code_steps::SETUP_CODE_STEPS;

pub fn list_secure_steps() -> Vec<StepDefinition<SecureWorld>> {
    let step_tables = [
        AGENT_SITE_STEPS,
        SANDBOX_LIMIT_STEPS,
        SANDBOX_VIEW_STEPS,
        SANDBOX_ESCAPE_STEPS,
        SANDBOX_RETURN_STEPS,
        SANDBOX_SECRET_STEPS,
        KEY_CHANGE_STEPS,
        REVOKING_RIGHT_STEPS,
        KEY_KEEPING_STEPS,
        KEY_SHARE_STEPS,
        OUTDATED_KEY_STEPS,
        PROTECTION_STEPS,
        RUN_TOKEN_STEPS,
        SECRET_LOG_STEPS,
        SETUP_CODE_STEPS,
    ];
    let mut steps = Vec::new();
    for step_table in step_tables {
        for step in step_table {
            steps.push(StepDefinition {
                pattern: step.pattern,
                handler: step.handler,
            });
        }
    }
    steps
}

pub fn load_secure_feature() -> Result<Feature, String> {
    load_bound_rules(SECURE_BY_DEFAULT_FEATURE)
}

fn run_secure_scenarios(tag: &str) -> Result<(), String> {
    let feature = load_secure_feature()?;
    let steps = list_secure_steps();
    run_tagged_scenarios(&feature, tag, &steps, SecureWorld::default)
        .map_err(describe)
}

#[test]
fn secure_by_default_server_scenarios_pass() -> Result<(), String> {
    run_secure_scenarios(SERVER_TAG)
}

#[test]
fn secure_by_default_runner_scenarios_pass() -> Result<(), String> {
    run_secure_scenarios(RUNNER_TAG)
}
