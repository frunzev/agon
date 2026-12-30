use agon_modules::tasks::TaskStatus;
use proptest::prelude::*;

use crate::server::single_active_run_properties::active_run_desk::{
    ObservedAction, RunAction, WorkKind, is_accepted, is_refused_as_running,
    open_desk, run_actions_strategy, work_kind_strategy,
};
use crate::support::server_properties::test_client::TestResponse;

const START_CASES: u32 = 6;

fn is_start(action: RunAction) -> bool {
    matches!(action, RunAction::Start | RunAction::SaveAndStart)
}

fn observe_actions(
    kind: WorkKind,
    actions: &[RunAction],
) -> Vec<ObservedAction> {
    let desk = open_desk(kind.schedule());
    desk.perform_all(actions)
}

fn find_answered_starts(
    observed: &[ObservedAction],
) -> Result<Vec<(&ObservedAction, &TestResponse)>, TestCaseError> {
    let mut answered_starts = Vec::new();
    for step in observed.iter().filter(|step| is_start(step.action)) {
        let Some(response) = &step.response else {
            return Err(TestCaseError::fail("a start always answers"));
        };
        answered_starts.push((step, response));
    }
    Ok(answered_starts)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(START_CASES))]

    #[test]
    fn test_start_run_property_a_refused_start_names_the_kind_and_keeps_all(
        actions in run_actions_strategy(),
        kind in work_kind_strategy(),
    ) {
        let observed = observe_actions(kind, &actions);

        for (step, response) in find_answered_starts(&observed)? {
            if is_accepted(response) {
                continue;
            }
            let is_refused = is_refused_as_running(response, kind);
            prop_assert!(is_refused, "{:?}", step);
            prop_assert_eq!(&step.runs_after, &step.runs_before);
            prop_assert_eq!(&step.task_after, &step.task_before);
            prop_assert_eq!(step.task_after.status, TaskStatus::Running);
        }
    }
}
