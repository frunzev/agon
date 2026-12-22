use orchestration_core::run::Run;
use orchestration_core::run_lifecycle::is_run_stopped;
use proptest::prelude::*;

use crate::single_active_run_properties::active_run_desk::{
    ObservedAction, RunAction, WorkKind, count_active_runs, is_accepted,
    is_refused_as_running, open_desk, run_actions_strategy,
    work_kind_strategy,
};
use crate::test_client::TestResponse;

const RETRY_CASES: u32 = 16;

#[derive(Clone, Debug)]
struct RetryCase {
    actions: Vec<RunAction>,
    kind: WorkKind,
}

struct AnsweredRetry<'observed> {
    step: &'observed ObservedAction,
    chosen_run: &'observed Run,
    response: &'observed TestResponse,
}

fn chosen_retry_run(observed: &ObservedAction) -> Option<&Run> {
    let RunAction::Retry { run_choice } = observed.action else {
        return None;
    };
    let runs = &observed.runs_before;
    if runs.is_empty() {
        return None;
    }
    Some(&runs[run_choice % runs.len()])
}

fn retries_of_stopped_runs(
    observed: &[ObservedAction],
) -> Vec<(&ObservedAction, &Run)> {
    let mut retries = Vec::new();
    for step in observed {
        let Some(chosen_run) = chosen_retry_run(step) else {
            continue;
        };
        if is_run_stopped(chosen_run.status) {
            retries.push((step, chosen_run));
        }
    }
    retries
}

fn assemble_retry_case(parts: (Vec<RunAction>, WorkKind)) -> RetryCase {
    let (actions, kind) = parts;
    RetryCase { actions, kind }
}

fn retry_case_strategy() -> impl Strategy<Value = RetryCase> {
    let actions = run_actions_strategy().prop_map(with_retries);
    (actions, work_kind_strategy()).prop_map(assemble_retry_case)
}

fn observe_retry_case(case: &RetryCase) -> Vec<ObservedAction> {
    let desk = open_desk(case.kind.schedule());
    desk.perform_all(&case.actions)
}

fn list_answered_retries(
    observed: &[ObservedAction],
) -> Result<Vec<AnsweredRetry<'_>>, TestCaseError> {
    let mut answered = Vec::new();
    for (step, chosen_run) in retries_of_stopped_runs(observed) {
        let Some(response) = &step.response else {
            return Err(TestCaseError::fail("a retry always answers"));
        };
        answered.push(AnsweredRetry {
            step,
            chosen_run,
            response,
        });
    }
    Ok(answered)
}

fn with_retries(actions: Vec<RunAction>) -> Vec<RunAction> {
    let mut mixed = Vec::new();
    for action in actions {
        mixed.push(action);
        mixed.push(RunAction::Retry { run_choice: 0 });
    }
    mixed
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RETRY_CASES))]

    #[test]
    fn test_retry_stored_run_property_retries_exactly_an_idle_latest_run(
        case in retry_case_strategy(),
    ) {
        let observed = observe_retry_case(&case);

        for answered in list_answered_retries(&observed)? {
            let AnsweredRetry {
                step,
                chosen_run,
                response,
            } = answered;
            let was_idle = count_active_runs(&step.runs_before) == 0;
            let latest_number =
                step.runs_before.iter().map(|run| run.number).max();
            let is_latest = latest_number == Some(chosen_run.number);
            let can_retry = was_idle && is_latest;
            prop_assert_eq!(is_accepted(response), can_retry, "{:?}", step);
            let retried = step
                .runs_after
                .iter()
                .find(|run| run.id == chosen_run.id);
            let is_reopened =
                retried.is_some_and(|run| !is_run_stopped(run.status));
            prop_assert_eq!(is_reopened, can_retry);
        }
    }

    #[test]
    fn test_retry_stored_run_property_a_refused_retry_keeps_every_run(
        case in retry_case_strategy(),
    ) {
        let observed = observe_retry_case(&case);

        for answered in list_answered_retries(&observed)? {
            if is_accepted(answered.response) {
                continue;
            }
            let step = answered.step;
            prop_assert_eq!(&step.runs_after, &step.runs_before);
            prop_assert_eq!(&step.task_after, &step.task_before);
        }
    }

    #[test]
    fn test_retry_stored_run_property_the_refusal_names_the_running_kind(
        case in retry_case_strategy(),
    ) {
        let observed = observe_retry_case(&case);

        for answered in list_answered_retries(&observed)? {
            let runs_before = &answered.step.runs_before;
            let was_idle = count_active_runs(runs_before) == 0;
            if !was_idle {
                prop_assert!(
                    is_refused_as_running(answered.response, case.kind),
                    "{:?}",
                    answered.step
                );
            }
        }
    }
}
