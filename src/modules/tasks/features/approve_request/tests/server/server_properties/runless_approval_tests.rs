use agon_modules::tasks::{
    ApprovalAction, ApprovalDecision, ApprovalRequest, CreateApprovalRequest,
    Runner, SetAcceptingRunsRequest,
};
use agon_shared::encryption::DeviceIdentity;
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::approval_decisions::decide_approval;
use crate::support::server_properties::approval_tests::pair_ready_runner;
use crate::support::server_properties::fixtures::Account;
use crate::support::server_properties::test_client::{TestServer, block_on};
use agon_modules::devices::AuditView;

const RUNLESS_CASES: u32 = 6;
const FEWEST_QUESTIONS: usize = 2;
const MOST_QUESTIONS: usize = 4;
const TARGET_PATTERN: &str = "[a-z]{1,12}";

pub async fn ask_without_a_run(
    test: &TestServer,
    runner: &DeviceIdentity,
    action: ApprovalAction,
) -> ApprovalRequest {
    let request = CreateApprovalRequest {
        id: None,
        run_id: None,
        action,
    };
    let response = test.post(runner, "/approvals", &request).await;
    assert_eq!(response.status, StatusCode::CREATED, "{response:?}");
    response.json()
}

async fn read_newest_event(test: &TestServer, account: &Account) -> String {
    let audit: AuditView = test.get(&account.owner, "/audit").await.json();
    let newest = audit.entries.last().expect("the audit log has an entry");
    newest.event.clone()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RUNLESS_CASES))]

    #[test]
    fn test_visible_approvals_property_runless_questions_come_in_order(
        targets in vec(TARGET_PATTERN, FEWEST_QUESTIONS..=MOST_QUESTIONS),
    ) {
        let test = TestServer::start();
        let (listed, last_event) = block_on(async {
            let (account, runner) = pair_ready_runner(&test).await;
            for target in &targets {
                let action = ApprovalAction::Deploy { target: target.clone() };
                ask_without_a_run(&test, &runner, action).await;
            }
            let listed: Vec<ApprovalRequest> =
                test.get(&account.owner, "/approvals").await.json();
            decide_approval(
                &test,
                &account.owner,
                &listed[0],
                ApprovalDecision::Approved,
            )
            .await;
            (listed, read_newest_event(&test, &account).await)
        });

        prop_assert_eq!(listed.len(), targets.len());
        for pair in listed.windows(2) {
            let first_position = (pair[0].requested_at, pair[0].id);
            let second_position = (pair[1].requested_at, pair[1].id);
            prop_assert!(first_position < second_position);
        }
        let ApprovalAction::Deploy { target } = &listed[0].action else {
            return Err(TestCaseError::fail("another action was listed"));
        };
        prop_assert_eq!(last_event, format!("Approved deploying to {target}"));
    }

    #[test]
    fn test_count_commits_property_names_one_commit_or_many(
        commit in "[0-9a-f]{7}",
    ) {
        let test = TestServer::start();
        let (account, runner) = block_on(pair_ready_runner(&test));

        for commit_count in 1..=MOST_QUESTIONS {
            let action = ApprovalAction::PushCommits {
                repository: "github.com/acme/app".to_owned(),
                branch: "release".to_owned(),
                commits: vec![commit.clone(); commit_count],
            };
            block_on(ask_without_a_run(&test, &runner, action));
            let event = block_on(read_newest_event(&test, &account));

            let noun = if commit_count == 1 { "commit" } else { "commits" };
            let pushing = format!("pushing {commit_count} {noun}");
            let expected = format!("Asked for approval of {pushing}");
            prop_assert_eq!(event, expected);
        }
    }

    #[test]
    fn test_switch_accepting_property_the_last_choice_stays(
        choices in vec(any::<bool>(), 1..=MOST_QUESTIONS),
    ) {
        let test = TestServer::start();
        let accepted = block_on(async {
            let (account, runner) = pair_ready_runner(&test).await;
            let runner_id = runner.device_id();
            let path = format!("/runners/{}/accepting", runner_id.0);
            let mut accepted = Vec::new();
            for choice in &choices {
                let request = SetAcceptingRunsRequest {
                    accepting_new_runs: *choice,
                };
                for _ in 0..2 {
                    let switched: Runner = test
                        .put(&account.owner, &path, &request)
                        .await
                        .json();
                    accepted.push(switched.accepting_new_runs);
                }
            }
            accepted
        });

        let mut expected = Vec::new();
        for choice in choices {
            expected.extend([choice, choice]);
        }
        prop_assert_eq!(accepted, expected);
    }
}
