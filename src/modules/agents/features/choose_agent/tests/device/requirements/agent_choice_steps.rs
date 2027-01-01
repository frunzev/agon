use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use super::agent_choice_refusal_steps::REFUSAL_STEPS;
use super::agon_place_steps::AGON_PLACE_STEPS;
use super::sandbox_place_steps::SANDBOX_PLACE_STEPS;
use crate::connect_agent::device::requirements::agent_cancelled_login_steps::CANCELLED_LOGIN_STEPS;
use crate::connect_agent::device::requirements::agent_login_state_steps::LOGIN_STATE_STEPS;
use crate::connect_agent::device::requirements::agent_removal_steps::REMOVAL_STEPS;
use crate::connect_agent::device::requirements::agent_subscription_steps::SUBSCRIPTION_STEPS;
use crate::connect_agent::device::requirements::sandbox_keeping_steps::SANDBOX_KEEPING_STEPS;
use crate::connect_agent::device::requirements::sandbox_login_steps::SANDBOX_LOGIN_STEPS;
use crate::connect_agent::device::requirements::sandbox_renewal_steps::SANDBOX_RENEWAL_STEPS;
use crate::connect_agent::device::requirements::sandbox_task_steps::SANDBOX_TASK_STEPS;
use crate::device::requirements::agent_choice_world::AgentChoiceWorld;
use crate::run_agent::device::requirements::agent_choice_run_steps::CHOSEN_RUN_STEPS;
use crate::support::error_description::describe;
pub use crate::support::requirements::bound_features::AGENT_CHOICE_FEATURE;
use crate::support::requirements::bound_features::{
    RUNNER_TAG, SERVER_TAG, load_bound_rules,
};
use crate::support::requirements::machine_communication_steps::join_step_tables;

pub fn list_agent_choice_steps() -> Vec<StepDefinition<AgentChoiceWorld>> {
    join_step_tables(&[
        CHOSEN_RUN_STEPS,
        REFUSAL_STEPS,
        LOGIN_STATE_STEPS,
        SUBSCRIPTION_STEPS,
        CANCELLED_LOGIN_STEPS,
        REMOVAL_STEPS,
        AGON_PLACE_STEPS,
        SANDBOX_PLACE_STEPS,
        SANDBOX_LOGIN_STEPS,
        SANDBOX_KEEPING_STEPS,
        SANDBOX_RENEWAL_STEPS,
        SANDBOX_TASK_STEPS,
    ])
}

pub fn load_agent_choice_feature() -> Result<Feature, String> {
    load_bound_rules(AGENT_CHOICE_FEATURE)
}

fn run_scenarios_tagged(tag: &str) -> Result<(), String> {
    let feature = load_agent_choice_feature()?;
    let steps = list_agent_choice_steps();
    run_tagged_scenarios(&feature, tag, &steps, AgentChoiceWorld::default)
        .map_err(describe)
}

#[test]
fn agent_choice_server_scenarios_pass() -> Result<(), String> {
    run_scenarios_tagged(SERVER_TAG)
}

#[test]
fn agent_choice_runner_scenarios_pass() -> Result<(), String> {
    run_scenarios_tagged(RUNNER_TAG)
}
