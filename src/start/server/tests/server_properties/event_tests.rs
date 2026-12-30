use std::time::Duration;

use agon_shared::changes::ChangeTopic;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    create_account, create_project,
};
use crate::support::server_properties::test_client::{TestServer, block_on};
use agon_modules::devices::EventsResponse;

const PATIENT_LONG_POLL_TIMEOUT: Duration = Duration::from_secs(5);
const DELAY_BEFORE_CHANGE: Duration = Duration::from_millis(20);

fn events_path(after: u64) -> String {
    format!("/events?after={after}")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_poll_events_property_refuses_a_position_that_is_no_number(
        position in "[a-z]{1,12}",
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let account = create_account(&test).await;
            let path = format!("/events?after={position}");
            test.get(&account.owner, &path).await.status
        });

        prop_assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    }
}

#[test]
fn a_waiting_poll_returns_empty_after_the_timeout() {
    let test = TestServer::start();
    let events: EventsResponse = block_on(async {
        let account = create_account(&test).await;
        let latest: EventsResponse =
            test.get(&account.owner, &events_path(0)).await.json();
        test.get(&account.owner, &events_path(latest.latest_sequence))
            .await
            .json()
    });

    assert_eq!(events.notifications.len(), 0);
    assert_eq!(events.latest_sequence, 1);
}

#[test]
fn a_waiting_poll_wakes_up_on_a_change() {
    let test =
        TestServer::start_with_long_poll_timeout(PATIENT_LONG_POLL_TIMEOUT);
    let events: EventsResponse = block_on(async {
        let account = create_account(&test).await;
        let waiting_path = events_path(1);
        let waiting_poll = test.get(&account.owner, &waiting_path);
        let later_change = async {
            tokio::time::sleep(DELAY_BEFORE_CHANGE).await;
            create_project(&test, &account).await
        };
        let (response, _project) = tokio::join!(waiting_poll, later_change);
        response.json()
    });

    assert_eq!(events.notifications.len(), 1);
    assert_eq!(events.notifications[0].topic, ChangeTopic::Projects);
}
