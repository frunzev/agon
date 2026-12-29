use orchestration_requirements::feature_model::Feature;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};

use crate::agent_trust_steps::AGENT_TRUST_STEPS;
use crate::bound_features::{RUNNER_TAG, SERVER_TAG};
use crate::checked_link_steps::CHECKED_LINK_STEPS;
use crate::communication_world::CommunicationWorld;
use crate::false_server_steps::FALSE_SERVER_STEPS;
use crate::fleet_text::describe;
use crate::link_listener_steps::LISTENER_STEPS;
use crate::link_steps::LINK_STEPS;
use crate::link_tamper_steps::TAMPER_STEPS;
use crate::link_world::LinkWorld;
use crate::lying_server_steps::LYING_SERVER_STEPS;
use crate::machine_key_steps::MACHINE_KEY_STEPS;
use crate::made_up_device_steps::MADE_UP_DEVICE_STEPS;
use crate::made_up_membership_steps::MADE_UP_MEMBERSHIP_STEPS;
use crate::moved_data_steps::MOVED_DATA_STEPS;
use crate::network_reach_steps::NETWORK_REACH_STEPS;
use crate::network_task_steps::NETWORK_TASK_STEPS;
use crate::pairing_code_steps::PAIRING_CODE_STEPS;
use crate::run_reading_steps::RUN_READING_STEPS;
use crate::runner_network_steps::RUNNER_NETWORK_STEPS;
use crate::secure_request_steps::SECURE_REQUEST_STEPS;
use crate::watch_trust_steps::WATCH_TRUST_STEPS;

pub const MACHINE_COMMUNICATION_FEATURE: &str =
    "machine-communication.feature";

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
        FALSE_SERVER_STEPS,
        LYING_SERVER_STEPS,
        MADE_UP_DEVICE_STEPS,
        MADE_UP_MEMBERSHIP_STEPS,
        MOVED_DATA_STEPS,
        NETWORK_REACH_STEPS,
    ])
}

pub fn load_bound_feature() -> Result<Feature, String> {
    load_requirement_feature(MACHINE_COMMUNICATION_FEATURE).map_err(describe)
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
