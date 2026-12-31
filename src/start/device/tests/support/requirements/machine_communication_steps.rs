use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use super::agent_trust_steps::AGENT_TRUST_STEPS;
use super::bound_features::{RUNNER_TAG, SERVER_TAG, load_bound_rules};
use super::checked_link_steps::CHECKED_LINK_STEPS;
use super::communication_world::CommunicationWorld;
use super::false_server_steps::FALSE_SERVER_STEPS;
use super::far_approval_steps::FAR_APPROVAL_STEPS;
use super::flooding_device_steps::FLOODING_DEVICE_STEPS;
use super::link_listener_steps::LISTENER_STEPS;
use super::link_steps::LINK_STEPS;
use super::link_tamper_steps::TAMPER_STEPS;
use super::link_world::LinkWorld;
use super::lying_server_steps::LYING_SERVER_STEPS;
use super::machine_key_steps::MACHINE_KEY_STEPS;
use super::made_up_device_steps::MADE_UP_DEVICE_STEPS;
use super::made_up_membership_steps::MADE_UP_MEMBERSHIP_STEPS;
use super::moved_data_steps::MOVED_DATA_STEPS;
use super::network_reach_steps::NETWORK_REACH_STEPS;
use super::network_task_steps::NETWORK_TASK_STEPS;
use super::pairing_code_steps::PAIRING_CODE_STEPS;
use super::relabelled_task_steps::RELABELLED_TASK_STEPS;
use super::run_reading_steps::RUN_READING_STEPS;
use super::runner_network_steps::RUNNER_NETWORK_STEPS;
use super::secure_request_steps::SECURE_REQUEST_STEPS;
use super::watch_trust_steps::WATCH_TRUST_STEPS;
use crate::support::error_description::describe;
pub use crate::support::requirements::bound_features::MACHINE_COMMUNICATION_FEATURE;

pub fn join_step_tables<World>(
    step_tables: &[&[StepDefinition<World>]],
) -> Vec<StepDefinition<World>> {
    let mut steps = Vec::new();
    for step_table in step_tables {
        for step in *step_table {
            steps.push(StepDefinition {
                pattern: step.pattern,
                handler: step.handler,
            });
        }
    }
    steps
}

pub fn list_server_steps() -> Vec<StepDefinition<CommunicationWorld>> {
    join_step_tables(&[
        SECURE_REQUEST_STEPS,
        NETWORK_TASK_STEPS,
        AGENT_TRUST_STEPS,
        PAIRING_CODE_STEPS,
        FAR_APPROVAL_STEPS,
        FLOODING_DEVICE_STEPS,
    ])
}

pub fn list_runner_steps() -> Vec<StepDefinition<LinkWorld>> {
    join_step_tables(&[
        LINK_STEPS,
        TAMPER_STEPS,
        LISTENER_STEPS,
        RUNNER_NETWORK_STEPS,
        CHECKED_LINK_STEPS,
        WATCH_TRUST_STEPS,
        MACHINE_KEY_STEPS,
        RUN_READING_STEPS,
        RELABELLED_TASK_STEPS,
        FALSE_SERVER_STEPS,
        LYING_SERVER_STEPS,
        MADE_UP_DEVICE_STEPS,
        MADE_UP_MEMBERSHIP_STEPS,
        MOVED_DATA_STEPS,
        NETWORK_REACH_STEPS,
    ])
}

pub fn load_bound_feature() -> Result<Feature, String> {
    load_bound_rules(MACHINE_COMMUNICATION_FEATURE)
}

#[test]
fn machine_communication_server_scenarios_pass() -> Result<(), String> {
    let feature = load_bound_feature()?;
    let steps = list_server_steps();
    run_tagged_scenarios(
        &feature,
        SERVER_TAG,
        &steps,
        CommunicationWorld::default,
    )
    .map_err(describe)
}

fn drop_server_scenarios(mut feature: Feature) -> Feature {
    for rule in &mut feature.rules {
        rule.scenarios.retain(|scenario| {
            let tags = &scenario.tags;
            !tags.iter().any(|tag| tag == SERVER_TAG)
        });
    }
    feature
}

#[test]
fn machine_communication_runner_scenarios_pass() -> Result<(), String> {
    let feature = drop_server_scenarios(load_bound_feature()?);
    let steps = list_runner_steps();
    run_tagged_scenarios(&feature, RUNNER_TAG, &steps, LinkWorld::default)
        .map_err(describe)
}
