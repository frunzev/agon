use agon_modules::agents::SetRuleEnabledRequest;
use agon_modules::devices::DeviceRole;
use agon_modules::projects::{
    RequirementReviewChoice, SetRequirementReviewRequest,
};
use agon_modules::tasks::{CreateApprovalRequest, SetAcceptingRunsRequest};
use agon_shared::ids::RunId;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::approval_tests::push_action;
use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::test_client::{TestServer, block_on};

const UNKNOWN_ITEM_CASES: u32 = 6;
const RUNNER_SEED: u8 = 63;

fn approved_scenario() -> RequirementReviewChoice {
    RequirementReviewChoice {
        repository_address: "local:/work/shop".to_owned(),
        feature: "shop.feature".to_owned(),
        scenario: "Scenario: pay".to_owned(),
        importance: None,
        approved: true,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(UNKNOWN_ITEM_CASES))]

    #[test]
    fn test_client_changes_property_an_unknown_item_changes_nothing(
        unknown_bits in any::<u128>(),
        is_switched_on in any::<bool>(),
    ) {
        let test = TestServer::start();
        let account = block_on(create_account(&test));
        let owner = &account.owner;
        let unknown = Uuid::from_u128(unknown_bits);
        let state_before = read_state(&test);

        let statuses = block_on(async {
            let rule_path = format!("/rules/{unknown}/enabled");
            let rule = SetRuleEnabledRequest {
                enabled: is_switched_on,
                proof: None,
            };
            let runner_path = format!("/runners/{unknown}/accepting");
            let accepting = SetAcceptingRunsRequest {
                accepting_new_runs: is_switched_on,
            };
            let reviews_path =
                format!("/projects/{unknown}/requirement-reviews");
            let review = SetRequirementReviewRequest {
                choice: approved_scenario(),
            };
            let member_path = format!("/workspaces/{unknown}/devices/any");
            [
                test.put(owner, &rule_path, &rule).await.status,
                test.put(owner, &runner_path, &accepting).await.status,
                test.get(owner, &reviews_path).await.status,
                test.put(owner, &reviews_path, &review).await.status,
                test.delete(owner, &member_path).await.status,
            ]
        });

        let [rule, runner, listed, reviewed, removed] = statuses;
        for status in [rule, runner, listed, reviewed] {
            prop_assert_eq!(status, StatusCode::NOT_FOUND);
        }
        prop_assert_eq!(removed, StatusCode::FORBIDDEN);
        prop_assert_eq!(read_state(&test), state_before);
    }

    #[test]
    fn test_create_approval_property_an_unknown_run_is_not_found(
        run_bits in any::<u128>(),
    ) {
        let test = TestServer::start();
        let runner = identity_from_seed(RUNNER_SEED);
        let status = block_on(async {
            let account = create_account(&test).await;
            pair_device(
                &test,
                &account,
                &runner,
                "mac-studio",
                DeviceRole::Runner,
            )
            .await;
            let request = CreateApprovalRequest {
                id: None,
                run_id: Some(RunId(Uuid::from_u128(run_bits))),
                action: push_action(),
            };
            test.post(&runner, "/approvals", &request).await.status
        });

        prop_assert_eq!(status, StatusCode::NOT_FOUND);
        prop_assert!(read_state(&test).approvals.is_empty());
    }
}
