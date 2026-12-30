use agon_modules::devices::ABANDONED_STEP_TIMEOUT;
use agon_modules::tasks::{RunnerTarget, requeue_abandoned_steps};
use agon_modules::workflows::{StepKind, Workflow};
use chrono::{DateTime, TimeDelta};
use proptest::prelude::*;

use crate::approve_request::server::finished_run_properties::approval_ending_support::{
    SUMMARY_PATTERN, ask_for_approval, list_open_requests,
};
use crate::support::server_properties::branching_fixtures::{
    branching_workflow, start_branching_run,
};
use crate::support::server_properties::claim_fixtures::{
    FIRST_RUNNER_SEED, claim_beside,
};
use crate::support::server_properties::fixtures::identity_from_seed;
use crate::support::server_properties::test_client::{TestServer, block_on};

const PARALLEL_STEP_NAMES: [&str; 2] = ["left", "right"];
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 2;
const MOST_SPARE_SECONDS: i64 = 60;

fn bind_steps_to_the_runner(bound_step_count: usize) -> Workflow {
    let mut steps = Vec::new();
    for step_name in PARALLEL_STEP_NAMES {
        steps.push((step_name, StepKind::Agent));
    }
    let mut workflow = branching_workflow(&steps, &[]);
    let runner = identity_from_seed(FIRST_RUNNER_SEED);
    for agent in workflow.agents.iter_mut().take(bound_step_count) {
        agent.runs_on = RunnerTarget::SpecificRunner {
            device_id: runner.device_id(),
        };
    }
    workflow
}

fn is_asked_after_a_silence(
    summary: &str,
    bound_step_count: usize,
    silence: TimeDelta,
) -> bool {
    let test = TestServer::start();
    let workflow = bind_steps_to_the_runner(bound_step_count);
    block_on(async {
        let started =
            start_branching_run(&test, workflow, RUNNER_COUNT, RUNNER_SLOTS)
                .await;
        let runner = &started.runners[0];
        let mut steps_in_work = Vec::new();
        for _step_name in PARALLEL_STEP_NAMES {
            let claimed = claim_beside(&test, runner, &steps_in_work).await;
            let assignment = claimed.assignment.expect("a step is ready");
            steps_in_work.push(assignment.step_in_work());
        }
        ask_for_approval(&test, runner, &started.run, summary).await;

        test.clock.advance(silence);
        requeue_abandoned_steps(&test.server, DateTime::UNIX_EPOCH)
            .expect("the requeue pass works");
        let owner = &started.account.owner;
        !list_open_requests(&test, owner).await.is_empty()
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_release_steps_property_a_kept_step_keeps_its_question(
        summary in SUMMARY_PATTERN,
        spare_seconds in 1..MOST_SPARE_SECONDS,
    ) {
        let spare_time = TimeDelta::seconds(spare_seconds);
        for bound_step_count in 0..=PARALLEL_STEP_NAMES.len() {
            for (silence, keeps_its_steps) in [
                (ABANDONED_STEP_TIMEOUT - spare_time, true),
                (ABANDONED_STEP_TIMEOUT + spare_time, false),
            ] {
                let is_asked = is_asked_after_a_silence(
                    &summary,
                    bound_step_count,
                    silence,
                );
                prop_assert_eq!(
                    is_asked,
                    keeps_its_steps,
                    "{} {}",
                    bound_step_count,
                    silence
                );
            }
        }
    }
}
