use chrono::{DateTime, TimeDelta};
use orchestration_core::device::RunnerTarget;
use orchestration_core::workflow::{StepKind, Workflow};
use orchestration_server::{ABANDONED_STEP_TIMEOUT, requeue_abandoned_steps};
use proptest::prelude::*;

use crate::branching_fixtures::{branching_workflow, start_branching_run};
use crate::claim_fixtures::{FIRST_RUNNER_SEED, claim_beside};
use crate::finished_run_properties::approval_ending_support::{
    SUMMARY_PATTERN, ask_for_approval, list_open_requests,
};
use crate::fixtures::identity_from_seed;
use crate::test_client::{TestServer, block_on};

const PARALLEL_STEP_NAMES: [&str; 2] = ["left", "right"];
const RUNNER_COUNT: u8 = 1;
const RUNNER_SLOTS: u32 = 2;
const MOST_EXTRA_SECONDS: i64 = 600;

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
    extra_seconds: i64,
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

        let extra_silence = TimeDelta::seconds(extra_seconds);
        test.clock.advance(ABANDONED_STEP_TIMEOUT + extra_silence);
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
        extra_seconds in 1..MOST_EXTRA_SECONDS,
    ) {
        for bound_step_count in 0..=PARALLEL_STEP_NAMES.len() {
            let is_asked = is_asked_after_a_silence(
                &summary,
                bound_step_count,
                extra_seconds,
            );
            let keeps_a_step = bound_step_count > 0;
            prop_assert_eq!(is_asked, keeps_a_step, "{}", bound_step_count);
        }
    }
}
