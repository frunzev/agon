use agon_modules::tasks::{RunStatus, RunStep, StepStatus};
use proptest::prelude::*;

use crate::repository_and_run_properties::step_status_support::{
    FINAL_STEP_STATUSES, OPEN_STEP_STATUSES, apply_to_single_step,
    change_known_step, fail_known_step, list_failure_bystanders,
    pair_bystander_steps, recorded_step, unfinished_run, with_chosen_step,
};
use crate::support::business_rules::entity_strategies::ordinary_timestamp;
use crate::support::business_rules::workflow_strategies::step_status;

proptest! {
    #[test]
    fn test_is_step_finished_property_final_statuses_record_the_end(
        step in recorded_step(),
        status in prop::sample::select(&FINAL_STEP_STATUSES[..]),
        at in ordinary_timestamp(),
    ) {
        let changed = apply_to_single_step(&step, status, at);

        let finished_at = changed.map(|step| step.finished_at);
        prop_assert_eq!(finished_at, Some(Some(at)));
    }

    #[test]
    fn test_is_step_finished_property_open_statuses_clear_the_end(
        step in recorded_step(),
        earlier_end in ordinary_timestamp(),
        status in prop::sample::select(&OPEN_STEP_STATUSES[..]),
        at in ordinary_timestamp(),
    ) {
        let reopened_step = RunStep {
            status: StepStatus::Running,
            finished_at: Some(earlier_end),
            ..step
        };

        let changed = apply_to_single_step(&reopened_step, status, at);

        let finished_at = changed.map(|step| step.finished_at);
        prop_assert_eq!(finished_at, Some(None));
    }

    #[test]
    fn test_is_step_finished_property_finishing_keeps_the_start(
        step in recorded_step(),
        status in prop::sample::select(&FINAL_STEP_STATUSES[..]),
        at in ordinary_timestamp(),
    ) {
        let changed = apply_to_single_step(&step, status, at);

        let started_at = changed.map(|step| step.started_at);
        prop_assert_eq!(started_at, Some(step.started_at));
    }

    #[test]
    fn test_skip_unfinished_steps_property_a_failure_leaves_nothing_open(
        (run, step_name) in with_chosen_step(unfinished_run()),
        at in ordinary_timestamp(),
    ) {
        let changed = fail_known_step(&run, &step_name, at)?;

        prop_assert_eq!(changed.status, RunStatus::Failed);
        let is_any_open = changed
            .steps
            .iter()
            .any(|step| OPEN_STEP_STATUSES.contains(&step.status));
        prop_assert!(!is_any_open);
    }

    #[test]
    fn test_skip_unfinished_steps_property_a_failure_keeps_finished_steps(
        (run, step_name) in with_chosen_step(unfinished_run()),
        at in ordinary_timestamp(),
    ) {
        let bystanders = list_failure_bystanders(&run, &step_name, at)?;

        for (before, after) in bystanders {
            if OPEN_STEP_STATUSES.contains(&before.status) {
                prop_assert_eq!(after.status, StepStatus::Skipped);
                prop_assert_eq!(after.finished_at, Some(at));
            } else {
                prop_assert_eq!(before, after);
            }
        }
    }

    #[test]
    fn test_skip_unfinished_steps_property_without_failure_skips_nothing(
        (run, step_name) in with_chosen_step(unfinished_run()),
        status in step_status(),
        at in ordinary_timestamp(),
    ) {
        prop_assume!(status != StepStatus::Failed);

        let changed = change_known_step(&run, &step_name, status, at)?;

        let bystanders = pair_bystander_steps(&run, &changed, &step_name);
        for (before, after) in bystanders {
            prop_assert_eq!(after.status, before.status);
        }
    }
}
