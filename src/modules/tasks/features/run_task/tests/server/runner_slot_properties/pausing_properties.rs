use axum::http::StatusCode;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::pair_runners;
use crate::support::server_properties::fixtures::create_account;
use crate::support::server_properties::foreign_address_properties::switch_runner;
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASE_COUNT: u32 = 6;
const RUNNER_COUNT: u8 = 2;
const SLOTS: u32 = 1;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASE_COUNT))]

    #[test]
    fn test_set_accepting_runs_property_a_runner_pauses_only_itself(
        choices in prop::collection::vec(any::<bool>(), 1..4),
    ) {
        let test = TestServer::start();
        block_on(async {
            let account = create_account(&test).await;
            let runners =
                pair_runners(&test, &account, RUNNER_COUNT, SLOTS).await;
            let [own, other] = runners.as_slice() else {
                panic!("two runners are paired");
            };
            let cases = [
                (own, own, StatusCode::OK),
                (own, other, StatusCode::FORBIDDEN),
                (&account.owner, other, StatusCode::OK),
            ];
            for choice in choices {
                for (caller, runner, expected) in cases {
                    let runner_id = runner.device_id();
                    let answer =
                        switch_runner(&test, caller, &runner_id, choice).await;
                    prop_assert_eq!(answer.status, expected);
                }
            }
            Ok(())
        })?;
    }
}
