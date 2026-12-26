use orchestration_core::task::TaskStatus;
use proptest::prelude::*;

use crate::single_active_run_properties::active_run_desk::{
    count_active_runs, open_desk, run_actions_strategy, work_kind_strategy,
};

const REFUSAL_CASES: u32 = 6;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REFUSAL_CASES))]

    #[test]
    fn test_refuse_second_active_run_property_task_status_follows_runs(
        actions in run_actions_strategy(),
        kind in work_kind_strategy(),
    ) {
        let desk = open_desk(kind.schedule());

        let observed = desk.perform_all(&actions);

        for step in &observed {
            let is_running = count_active_runs(&step.runs_after) == 1;
            let expected_status = if is_running {
                TaskStatus::Running
            } else {
                TaskStatus::ToDo
            };
            prop_assert_eq!(step.task_after.status, expected_status);
        }
    }
}
