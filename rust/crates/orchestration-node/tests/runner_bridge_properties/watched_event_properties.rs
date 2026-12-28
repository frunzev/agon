use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_node::runner_bridge::keep_watched_events;
use proptest::prelude::*;

const WATCHED_EVENT_CASES: u32 = 2;

fn run_event_strategy() -> impl Strategy<Value = RunEvent> {
    prop_oneof![
        "[a-z0-9-]{1,12}".prop_map(|session| RunEvent::SessionStarted {
            session,
            step_name: None,
        }),
        "[a-z/]{1,12}".prop_map(|branch| RunEvent::WorktreeCreated { branch }),
        Just(RunEvent::Finished),
        ("[a-z]{1,8}", "[a-z./]{1,12}", "[a-z +-]{0,30}").prop_map(
            |(step_name, address, patch)| RunEvent::UnfinishedWorkSaved {
                step_name,
                changes: vec![RepositoryPatch {
                    address,
                    patch,
                    saved_by: None,
                }],
            }
        ),
    ]
}

fn is_unfinished_work(event: &RunEvent) -> bool {
    matches!(event, RunEvent::UnfinishedWorkSaved { .. })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WATCHED_EVENT_CASES))]

    #[test]
    fn test_keep_watched_events_property_drops_only_unfinished_work(
        events in proptest::collection::vec(run_event_strategy(), 0..12),
    ) {
        let watched = keep_watched_events(&events);

        let mut expected = Vec::new();
        for event in &events {
            if !is_unfinished_work(event) {
                expected.push(event.clone());
            }
        }
        prop_assert_eq!(watched, expected);
    }
}
