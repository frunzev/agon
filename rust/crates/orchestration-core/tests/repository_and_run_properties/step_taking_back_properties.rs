use orchestration_core::identifiers::DeviceId;
use orchestration_core::run::{Run, RunStatus, RunStep, StepStatus};
use orchestration_core::run_lifecycle::is_step_taken_back;
use proptest::prelude::*;

use crate::entity_strategies::device_identifier;
use crate::repository_and_run_properties::step_status_support::{
    OPEN_STEP_STATUSES, recorded_step,
};
use crate::run_fixtures::run_with_steps;

const STOPPED_RUN_STATUSES: [RunStatus; 2] =
    [RunStatus::Failed, RunStatus::Cancelled];

fn give_step(step: RunStep, holder: &DeviceId, status: StepStatus) -> RunStep {
    RunStep {
        runner: Some(holder.clone()),
        status,
        ..step
    }
}

proptest! {
    #[test]
    fn test_is_step_taken_back_property_a_step_in_work_stays_with_its_runner(
        step in recorded_step(),
        holder in device_identifier(),
        status in prop::sample::select(&OPEN_STEP_STATUSES[..]),
    ) {
        let held_step = give_step(step, &holder, status);
        let run = run_with_steps(vec![held_step.clone()]);

        prop_assert!(!is_step_taken_back(&run, &held_step.name, &holder));
    }

    #[test]
    fn test_is_step_taken_back_property_a_stopped_run_takes_all_steps_back(
        step in recorded_step(),
        holder in device_identifier(),
        status in prop::sample::select(&OPEN_STEP_STATUSES[..]),
        run_status in prop::sample::select(&STOPPED_RUN_STATUSES[..]),
    ) {
        let held_step = give_step(step, &holder, status);
        let stopped_run = Run {
            status: run_status,
            ..run_with_steps(vec![held_step.clone()])
        };

        let step_name = &held_step.name;
        prop_assert!(is_step_taken_back(&stopped_run, step_name, &holder));
    }

    #[test]
    fn test_is_step_taken_back_property_only_the_holder_keeps_a_step(
        step in recorded_step(),
        asking_runner in device_identifier(),
        other_name in "[A-Z]{1,8}",
    ) {
        let is_holder = step.runner.as_ref() == Some(&asking_runner);
        let run = run_with_steps(vec![step.clone()]);

        let is_taken = is_step_taken_back(&run, &step.name, &asking_runner);

        prop_assert_eq!(is_taken, !is_holder);
        prop_assert!(is_step_taken_back(&run, &other_name, &asking_runner));
    }

    #[test]
    fn test_is_step_taken_back_property_a_skipped_step_ends_beside_a_woken(
        step in recorded_step(),
        holder in device_identifier(),
        woken_name in "[A-Z]{1,8}",
    ) {
        let woken_step = RunStep {
            name: woken_name,
            runner: None,
            ..step.clone()
        };
        let skipped_step = give_step(step, &holder, StepStatus::Skipped);
        let run = run_with_steps(vec![skipped_step.clone(), woken_step]);

        prop_assert!(is_step_taken_back(&run, &skipped_step.name, &holder));
    }
}
