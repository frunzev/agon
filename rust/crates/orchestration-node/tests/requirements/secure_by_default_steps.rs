use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use crate::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::container_network_steps::CONTAINER_NETWORK_STEPS;
use crate::fleet_text::describe;
use crate::key_change_steps::KEY_CHANGE_STEPS;
use crate::key_keeping_steps::KEY_KEEPING_STEPS;
use crate::protection_steps::PROTECTION_STEPS;
use crate::run_token_steps::RUN_TOKEN_STEPS;
use crate::secret_log_steps::SECRET_LOG_STEPS;
use crate::secure_world::SecureWorld;
use crate::setup_code_steps::SETUP_CODE_STEPS;

pub const SECURE_BY_DEFAULT_FEATURE: &str = "secure-by-default.feature";

pub fn list_secure_steps() -> Vec<StepDefinition<SecureWorld>> {
    let step_tables = [
        CONTAINER_NETWORK_STEPS,
        KEY_CHANGE_STEPS,
        KEY_KEEPING_STEPS,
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
    load_requirement_feature(SECURE_BY_DEFAULT_FEATURE).map_err(describe)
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
