use axum::http::StatusCode;
use orchestration_api::routes::RUN_REPOSITORY_ACCESS;
use orchestration_api::work::{RepositoryAccessRequest, RunAssignment};
use orchestration_core::device::RunnerTarget;
use orchestration_core::identifiers::RunId;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::run_tokens::digest_run_token;
use proptest::prelude::*;
use uuid::Uuid;

use crate::claim_fixtures::{
    claim, claim_workspace_task, create_account_with_runner, pair_runners,
    queue_runs,
};
use crate::device_role_fixtures::read_state;
use crate::fixtures::{create_account, create_project};
use crate::follow_up_fixtures::{end_run, run_ending_strategy};
use crate::run_fixtures::ClaimedRun;
use crate::test_client::{TestServer, block_on};

const RUNNER_SLOTS: u32 = 1;

#[derive(Debug)]
struct TokenHolder {
    claimed: ClaimedRun,
    access: RepositoryAccessRequest,
}

fn access_of(
    assignment: &RunAssignment,
    repository_address: &str,
) -> RepositoryAccessRequest {
    let run_token = assignment.run_token.clone();
    RepositoryAccessRequest {
        step_name: assignment.step_name.clone(),
        run_token: run_token.expect("every assignment carries a run token"),
        repository_address: repository_address.to_owned(),
    }
}

async fn start_token_holder(test: &TestServer) -> TokenHolder {
    let account = create_account(test).await;
    let project = create_project(test, &account).await;
    let mut runners = pair_runners(test, &account, 2, RUNNER_SLOTS).await;
    let other = runners.remove(1);
    let holder = runners.remove(0);
    let target = RunnerTarget::SpecificRunner {
        device_id: holder.device_id(),
    };
    queue_runs(test, &account, project.id, &target, 1).await;
    let assignment = claim(test, &holder).await.assignment;
    let assignment = assignment.expect("the named runner gets the run");
    let access = access_of(&assignment, &project.repositories[0].address);
    TokenHolder {
        claimed: ClaimedRun {
            account,
            holder,
            other,
            run: assignment.run,
        },
        access,
    }
}

async fn ask_access(
    test: &TestServer,
    caller: &DeviceIdentity,
    run_id: RunId,
    access: &RepositoryAccessRequest,
) -> StatusCode {
    let path =
        RUN_REPOSITORY_ACCESS.replace("{run_id}", &run_id.0.to_string());
    test.post(caller, &path, access).await.status
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    #[test]
    fn test_check_repository_access_property_opens_only_what_was_given(
        other_text in "[a-z0-9]{1,64}",
        ask_count in 1_usize..4,
    ) {
        let test = TestServer::start();
        let (opened, refused) = block_on(async {
            let TokenHolder { claimed, access } =
                start_token_holder(&test).await;
            let holder = &claimed.holder;
            let run_id = claimed.run.id;
            let mut opened = Vec::new();
            for _ in 0..ask_count {
                opened.push(ask_access(&test, holder, run_id, &access).await);
            }
            let changed_requests = [
                RepositoryAccessRequest {
                    run_token: other_text.clone(),
                    ..access.clone()
                },
                RepositoryAccessRequest {
                    repository_address: other_text.clone(),
                    ..access.clone()
                },
                RepositoryAccessRequest {
                    step_name: format!("{}{other_text}", access.step_name),
                    ..access.clone()
                },
            ];
            let mut refused = Vec::new();
            for changed in &changed_requests {
                refused.push(ask_access(&test, holder, run_id, changed).await);
            }
            for stranger in [&claimed.other, &claimed.account.owner] {
                let status =
                    ask_access(&test, stranger, run_id, &access).await;
                refused.push(status);
            }
            (opened, refused)
        });

        for status in opened {
            prop_assert_eq!(status, StatusCode::NO_CONTENT);
        }
        for status in refused {
            prop_assert_eq!(status, StatusCode::FORBIDDEN);
        }
    }

    #[test]
    fn test_check_repository_access_property_unknown_runs_are_not_found(
        run_number in any::<u128>(),
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let TokenHolder { claimed, access } =
                start_token_holder(&test).await;
            let run_id = RunId(Uuid::from_u128(run_number));
            ask_access(&test, &claimed.holder, run_id, &access).await
        });

        prop_assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[test]
    fn test_withdraw_ended_tokens_property_an_ended_run_opens_nothing(
        ending in run_ending_strategy(),
    ) {
        let test = TestServer::start();
        let (run_id, status) = block_on(async {
            let TokenHolder { claimed, access } =
                start_token_holder(&test).await;
            end_run(&test, &claimed, ending).await;
            let run_id = claimed.run.id;
            let status =
                ask_access(&test, &claimed.holder, run_id, &access).await;
            (run_id, status)
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
        prop_assert!(read_state(&test).runs[&run_id].run_tokens.is_empty());
    }

    #[test]
    fn test_issue_run_token_property_the_server_keeps_only_the_digest(
        extra_run_count in 0_usize..3,
    ) {
        let test = TestServer::start();
        let holder = block_on(async {
            let holder = start_token_holder(&test).await;
            let account = &holder.claimed.account;
            let project = create_project(&test, account).await;
            let target = RunnerTarget::AnyFreeRunner;
            queue_runs(&test, account, project.id, &target, extra_run_count)
                .await;
            holder
        });

        let state = read_state(&test);
        let access = &holder.access;
        let record = &state.runs[&holder.claimed.run.id];
        let stored = &record.run_tokens[&access.step_name];
        prop_assert_eq!(&stored.digest, &digest_run_token(&access.run_token));
        let saved_text = serde_json::to_string(&state)
            .map_err(|error| TestCaseError::fail(error.to_string()))?;
        prop_assert!(!saved_text.contains(&access.run_token));
        let token_count: usize = state
            .runs
            .values()
            .map(|record| record.run_tokens.len())
            .sum();
        prop_assert_eq!(token_count, 1);
    }

    #[test]
    fn test_issue_run_token_property_work_without_a_project_opens_nothing(
        repository_address in "[a-z0-9:/.]{0,40}",
    ) {
        let test = TestServer::start();
        let status = block_on(async {
            let (account, runner) =
                create_account_with_runner(&test, RUNNER_SLOTS).await;
            let assignment =
                claim_workspace_task(&test, &account, &runner).await;
            let access = access_of(&assignment, &repository_address);
            ask_access(&test, &runner, assignment.run.id, &access).await
        });

        prop_assert_eq!(status, StatusCode::FORBIDDEN);
    }
}
