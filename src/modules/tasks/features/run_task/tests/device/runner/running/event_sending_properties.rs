use agon_modules::tasks::{
    ChatAuthor, MOST_EVENTS_AT_ONCE, RunEvent, chat_appended, send_run_events,
};
use agon_shared::ids::{RunId, generate_uuid};
use chrono::DateTime;
use proptest::prelude::*;
use tokio::runtime::Builder;

use crate::support::runner::fake_server::FakeServer;

const MOST_EVENTS: usize = MOST_EVENTS_AT_ONCE * 3;

fn write_events(count: usize) -> Vec<RunEvent> {
    let mut events = Vec::new();
    for position in 0..count {
        let text = position.to_string();
        let at = DateTime::UNIX_EPOCH;
        events.push(chat_appended(ChatAuthor::Agent, &text, at));
    }
    events
}

proptest! {
    #[test]
    fn test_send_run_events_property_every_event_arrives_in_order(
        count in 0..MOST_EVENTS,
    ) {
        let server = FakeServer::with_queue(Vec::new());
        let run_id = RunId(generate_uuid());
        let events = write_events(count);

        let runtime = Builder::new_current_thread().build();
        let sending = send_run_events(&server, run_id, events.clone());
        let sent = runtime.expect("a runtime starts").block_on(sending);

        prop_assert!(sent.is_ok());
        prop_assert_eq!(server.events_of(run_id), events);
    }
}
