use orchestration_core::run::{Run, RunStatus};
use orchestration_core::run_lifecycle::{
    RunProblem, apply_step_status, require_changeable_step,
};
use orchestration_core::step_results::record_step_result;
use proptest::prelude::*;

use crate::entity_strategies::ordinary_timestamp;
use crate::repository_and_run_properties::step_status_support::{
    chosen_step_name, unfinished_run,
};
use crate::workflow_strategies::step_status;

const RECORDED_RESULT: &str = "done";
const FINISHED_RUN_STATUSES: [RunStatus; 3] =
    [RunStatus::Done, RunStatus::Failed, RunStatus::Cancelled];

fn finished_run() -> impl Strategy<Value = Run> {
    (
        unfinished_run(),
        proptest::sample::select(&FINISHED_RUN_STATUSES),
    )
        .prop_map(|(run, status)| Run { status, ..run })
}

proptest! {
    #[test]
    fn test_require_changeable_step_property_accepts_known_open_steps(
        run in unfinished_run(),
        choice in any::<prop::sample::Index>(),
    ) {
        let step_name = chosen_step_name(&run, choice);

        prop_assert_eq!(require_changeable_step(&run, &step_name), Ok(()));
    }

    #[test]
    fn test_require_changeable_step_property_refuses_finished_runs(
        run in finished_run(),
        step_name in any::<String>(),
        status in step_status(),
        at in ordinary_timestamp(),
    ) {
        let checked = require_changeable_step(&run, &step_name);
        let recorded =
            record_step_result(&run, &step_name, RECORDED_RESULT, None);
        let applied = apply_step_status(&run, &step_name, status, at);

        let refusal = Some(RunProblem::RunAlreadyFinished);
        prop_assert_eq!(checked.err(), refusal.clone());
        prop_assert_eq!(recorded.err(), refusal.clone());
        prop_assert_eq!(applied.err(), refusal);
    }

    #[test]
    fn test_require_changeable_step_property_refuses_unknown_steps(
        run in unfinished_run(),
        step_name in any::<String>(),
    ) {
        prop_assume!(run.steps.iter().all(|step| step.name != step_name));

        let checked = require_changeable_step(&run, &step_name);
        let recorded =
            record_step_result(&run, &step_name, RECORDED_RESULT, None);

        let refusal = Some(RunProblem::UnknownStep { step_name });
        prop_assert_eq!(checked.err(), refusal.clone());
        prop_assert_eq!(recorded.err(), refusal);
    }
}
