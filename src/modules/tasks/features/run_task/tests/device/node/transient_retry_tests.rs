use std::collections::VecDeque;
use std::future::ready;
use std::time::Duration;

use agon_modules::devices::NodeError;
use agon_modules::tasks::{
    ApprovalDecision, FIRST_RETRY_DELAY, LONGEST_RETRY_DELAY,
    next_retry_delay, retry_transient,
};
use proptest::prelude::*;
use proptest::strategy::LazyJust;
use tokio::runtime::Runtime;
use tokio::time::Instant;

use crate::support::node_error_strategies::{
    refused_request, server_error, try_again_answer,
};
use crate::support::property_failure::fail;

const MOST_FAILURES: usize = 12;
const MOST_DELAY_STEPS: usize = 40;

type ScriptedAnswer = Result<ApprovalDecision, NodeError>;

#[derive(Debug)]
struct RetryRecord {
    outcome: Result<ApprovalDecision, String>,
    attempts: usize,
    waited: Duration,
}

fn transient_failure() -> impl Strategy<Value = NodeError> {
    prop_oneof![
        "[a-z ]{1,20}".prop_map(NodeError::ServerUnreachable),
        server_error(),
        try_again_answer(),
    ]
}

fn transient_failures() -> impl Strategy<Value = Vec<NodeError>> {
    proptest::collection::vec(transient_failure(), 0..MOST_FAILURES)
}

fn definite_failure() -> impl Strategy<Value = NodeError> {
    prop_oneof![
        refused_request(),
        "[a-z ]{1,20}".prop_map(NodeError::UntrustedDecision),
        LazyJust::new(|| NodeError::NoAccount),
    ]
}

fn any_decision() -> impl Strategy<Value = ApprovalDecision> {
    prop_oneof![
        Just(ApprovalDecision::Approved),
        Just(ApprovalDecision::Denied),
    ]
}

fn paused_runtime() -> Result<Runtime, TestCaseError> {
    tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .map_err(fail)
}

fn run_script(
    script: Vec<ScriptedAnswer>,
) -> Result<RetryRecord, TestCaseError> {
    let runtime = paused_runtime()?;
    let mut answers: VecDeque<ScriptedAnswer> = script.into();
    let mut attempts = 0;
    let started = runtime.block_on(async { Instant::now() });

    let outcome = runtime.block_on(retry_transient(|| {
        attempts += 1;
        let answer = answers.pop_front().unwrap_or(Err(NodeError::NoAccount));
        ready(answer)
    }));

    let waited = runtime.block_on(async { started.elapsed() });
    Ok(RetryRecord {
        outcome: outcome.map_err(|problem| problem.to_string()),
        attempts,
        waited,
    })
}

fn expected_wait(failure_count: usize) -> Duration {
    let mut total = Duration::ZERO;
    let mut delay = FIRST_RETRY_DELAY;
    for _ in 0..failure_count {
        total += delay;
        delay = next_retry_delay(delay);
    }
    total
}

proptest! {
    #[test]
    fn test_retry_transient_property_transient_failures_end_in_the_decision(
        failures in transient_failures(),
        decision in any_decision(),
    ) {
        let failure_count = failures.len();
        let mut script: Vec<ScriptedAnswer> =
            failures.into_iter().map(Err).collect();
        script.push(Ok(decision));

        let record = run_script(script)?;

        prop_assert_eq!(record.outcome, Ok(decision));
        prop_assert_eq!(record.attempts, failure_count + 1);
        prop_assert_eq!(record.waited, expected_wait(failure_count));
    }

    #[test]
    fn test_retry_transient_property_a_definite_failure_stops_at_once(
        failures in transient_failures(),
        definite in definite_failure(),
        decision in any_decision(),
    ) {
        let failure_count = failures.len();
        let expected_problem = definite.to_string();
        let mut script: Vec<ScriptedAnswer> =
            failures.into_iter().map(Err).collect();
        script.push(Err(definite));
        script.push(Ok(decision));

        let record = run_script(script)?;

        prop_assert_eq!(record.outcome, Err(expected_problem));
        prop_assert_eq!(record.attempts, failure_count + 1);
    }

    #[test]
    fn test_next_retry_delay_property_doubles_up_to_the_cap(
        step_count in 0..MOST_DELAY_STEPS,
    ) {
        let mut delay = FIRST_RETRY_DELAY;
        for _ in 0..step_count {
            let next_delay = next_retry_delay(delay);

            prop_assert!(next_delay >= delay);
            prop_assert!(next_delay <= LONGEST_RETRY_DELAY);
            prop_assert_eq!(next_delay, (delay * 2).min(LONGEST_RETRY_DELAY));
            delay = next_delay;
        }
    }
}
