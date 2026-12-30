use agon_modules::tasks::RunEvent;
use axum::http::StatusCode;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::server::chat_follow_up_properties::follow_up_desk::{
    open_follow_up_desk, run_endings_strategy,
};
use crate::support::server_properties::follow_up_fixtures::{
    agent_message, person_message,
};
use crate::support::server_properties::run_fixtures::post_events;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::block_on;

const RELAY_CASES: u32 = 8;
const MOST_AGENT_MESSAGES: usize = 3;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RELAY_CASES))]

    #[test]
    fn test_apply_run_event_property_a_runner_never_writes_as_the_person(
        endings in run_endings_strategy(),
        has_active_run in any::<bool>(),
        chosen_run in any::<Index>(),
        agent_message_count in 0..=MOST_AGENT_MESSAGES,
        chosen_place in any::<Index>(),
    ) {
        let (status, before, after) = block_on(async {
            let desk = open_follow_up_desk().await;
            desk.run_all_to_end(&endings).await;
            if has_active_run {
                desk.start().await;
                desk.claim().await;
            }
            let runs = desk.list_runs().await;

            let mut messages = Vec::new();
            for position in 0..agent_message_count {
                messages.push(agent_message(&desk.test, position));
            }
            let place = chosen_place.index(messages.len() + 1);
            messages.insert(place, person_message(&desk.test, place));
            let events = messages
                .into_iter()
                .map(|message| RunEvent::ChatAppended { message })
                .collect();

            let before = read_state(&desk.test);
            let run = chosen_run.get(&runs);
            let (status, _run) =
                post_events(&desk.test, &desk.runner, run, events).await;
            (status, before, read_state(&desk.test))
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
        prop_assert_eq!(after, before);
    }
}
