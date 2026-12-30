use agon_modules::projects::{PROJECTS, SaveProjectRequest};
use agon_shared::encryption::RequestHeaderValues;
use axum::http::{Method, StatusCode};
use chrono::TimeDelta;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::{
    Account, create_account, sample_project,
};
use crate::support::server_properties::server_group_fixtures::{
    copy_to_backup, start_group, term_for,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on, encode_json, sign_headers,
};

const COUNTED_CASES: u32 = 12;
const LONGEST_AGE_SECONDS: i64 = 300;
const LONGEST_STEP_SECONDS: i64 = 86_400;
const TAKEOVER_TERM_NUMBER: u64 = 2;
const ALREADY_USED: &str = "the request was already used";

struct SignedSaving {
    body: Vec<u8>,
    headers: RequestHeaderValues,
}

impl SignedSaving {
    fn prepare(test: &TestServer, account: &Account) -> Self {
        let project = sample_project(account.workspace_id);
        let body = encode_json(&SaveProjectRequest { project });
        let owner = &account.owner;
        let headers =
            sign_headers(owner, &Method::POST, PROJECTS, &body, test.now());
        Self { body, headers }
    }

    async fn send_to(&self, test: &TestServer) -> TestResponse {
        let body = self.body.clone();
        test.send_with_headers(Method::POST, PROJECTS, body, &self.headers)
            .await
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(COUNTED_CASES))]

    #[test]
    fn test_remember_property_a_restart_forgets_no_counted_request(
        age_seconds in 0..=LONGEST_AGE_SECONDS,
        restart_count in 1..4_usize,
    ) {
        let mut test = TestServer::start();

        let (first, again) = block_on(async {
            let account = create_account(&test).await;
            let saving = SignedSaving::prepare(&test, &account);
            let first = saving.send_to(&test).await;
            for _ in 0..restart_count {
                test = test.restart();
            }
            test.clock.advance(TimeDelta::seconds(age_seconds));
            (first, saving.send_to(&test).await)
        });

        prop_assert_eq!(first.status, StatusCode::OK);
        prop_assert_eq!(again.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(again.error_message(), ALREADY_USED);
    }

    #[test]
    fn test_admit_property_a_clock_step_frees_no_counted_request(
        step_seconds in -LONGEST_STEP_SECONDS..=LONGEST_STEP_SECONDS,
    ) {
        let test = TestServer::start();
        let step = TimeDelta::seconds(step_seconds);

        let (between, again, fresh) = block_on(async {
            let account = create_account(&test).await;
            let saving = SignedSaving::prepare(&test, &account);
            saving.send_to(&test).await;
            test.clock.advance(step);
            let between = test.get(&account.owner, PROJECTS).await;
            test.clock.advance(-step);
            let again = saving.send_to(&test).await;
            (between, again, test.get(&account.owner, PROJECTS).await)
        });

        prop_assert_eq!(between.status, StatusCode::OK);
        prop_assert_eq!(again.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(again.error_message(), ALREADY_USED);
        prop_assert_eq!(fresh.status, StatusCode::OK);
    }

    #[test]
    fn test_install_replica_property_a_backup_learns_the_counted_requests(
        age_seconds in 0..=LONGEST_AGE_SECONDS,
    ) {
        let fixture = block_on(start_group());
        let saving = SignedSaving::prepare(&fixture.active, &fixture.account);
        let term = term_for(
            &fixture.backup_device,
            &fixture.backup,
            TAKEOVER_TERM_NUMBER,
        );

        let first = block_on(saving.send_to(&fixture.active));
        block_on(copy_to_backup(&fixture))?;
        fixture.backup.server.take_over(&term)?;
        fixture.backup.clock.advance(TimeDelta::seconds(age_seconds));
        let again = block_on(saving.send_to(&fixture.backup));

        prop_assert_eq!(first.status, StatusCode::OK);
        prop_assert_eq!(again.status, StatusCode::UNAUTHORIZED);
        prop_assert_eq!(again.error_message(), ALREADY_USED);
    }
}
