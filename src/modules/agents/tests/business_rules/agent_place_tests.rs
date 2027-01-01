use agon_modules::agents::{
    AgentPlace, SandboxKind, choose_place, find_sandbox_place,
};
use agon_modules::tasks::Task;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::Value;

use crate::support::business_rules::entity_strategies::{
    agent_place, example_task,
};

const MAXIMUM_OFFERS: usize = 4;
const PLACE_FIELD: &str = "agent_place";
const ALL_SANDBOX_KINDS: [SandboxKind; 3] = [
    SandboxKind::Container,
    SandboxKind::MicroVirtualMachine,
    SandboxKind::LocalProcess,
];

fn sandbox_kind() -> impl Strategy<Value = SandboxKind> {
    proptest::sample::select(ALL_SANDBOX_KINDS.to_vec())
}

fn fail_with(error: &serde_json::Error) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

proptest! {
    #[test]
    fn test_choose_place_property_only_the_sandbox_replaces_a_wish(
        offers in vec(agent_place(), 0..MAXIMUM_OFFERS),
        wanted in agent_place(),
    ) {
        let chosen = choose_place(&offers, Some(wanted));

        let expected = if offers.contains(&wanted) {
            Some(wanted)
        } else {
            let has_sandbox = offers.contains(&AgentPlace::Container);
            has_sandbox.then_some(AgentPlace::Container)
        };
        prop_assert_eq!(chosen, expected);
    }

    #[test]
    fn test_choose_place_property_a_sandbox_wish_never_leaves_it(
        offers in vec(agent_place(), 0..MAXIMUM_OFFERS),
    ) {
        let chosen = choose_place(&offers, Some(AgentPlace::Container));

        prop_assert_ne!(chosen, Some(AgentPlace::LocalProcess));
    }

    #[test]
    fn test_choose_place_property_no_wish_takes_the_sandbox_if_there_is_one(
        offers in vec(agent_place(), 0..MAXIMUM_OFFERS),
    ) {
        let chosen = choose_place(&offers, None);

        let has_sandbox = offers.contains(&AgentPlace::Container);
        let expected = if has_sandbox {
            Some(AgentPlace::Container)
        } else {
            offers.first().copied()
        };
        prop_assert_eq!(chosen, expected);
    }

    #[test]
    fn test_find_sandbox_place_property_kinds_never_share_a_place(
        first in sandbox_kind(),
        second in sandbox_kind(),
    ) {
        let first_place = find_sandbox_place(first);
        let second_place = find_sandbox_place(second);

        if first != second && first_place.is_some() {
            prop_assert_ne!(first_place, second_place);
        }
    }

    #[test]
    fn test_find_sandbox_place_property_every_place_has_a_sandbox_kind(
        wanted in agent_place(),
    ) {
        let places: Vec<Option<AgentPlace>> = ALL_SANDBOX_KINDS
            .into_iter()
            .map(find_sandbox_place)
            .collect();

        prop_assert!(places.contains(&Some(wanted)));
    }

    #[test]
    fn test_task_property_the_agent_place_round_trips(
        wanted in proptest::option::of(agent_place()),
    ) {
        let task = Task {
            agent_place: wanted,
            ..example_task()
        };

        let encoded = serde_json::to_value(&task)
            .map_err(|error| fail_with(&error))?;
        let decoded: Task = serde_json::from_value(encoded)
            .map_err(|error| fail_with(&error))?;

        prop_assert_eq!(decoded, task);
    }

    #[test]
    fn test_task_property_tasks_saved_before_places_run_in_the_sandbox(
        wanted in proptest::option::of(agent_place()),
    ) {
        let task = Task {
            agent_place: wanted,
            ..example_task()
        };
        let mut encoded = serde_json::to_value(&task)
            .map_err(|error| fail_with(&error))?;
        if let Value::Object(fields) = &mut encoded {
            fields.remove(PLACE_FIELD);
        }

        let decoded: Task = serde_json::from_value(encoded)
            .map_err(|error| fail_with(&error))?;

        prop_assert_eq!(decoded.agent_place, Some(AgentPlace::Container));
    }
}
