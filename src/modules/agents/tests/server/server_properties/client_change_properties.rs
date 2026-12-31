use agon_modules::agents::{RULES, SaveRuleRequest};
use agon_modules::devices::DeviceRole;
use agon_modules::projects::SetProtectedFilesRequest;
use agon_modules::tasks::ChangeWorkspaceApprovalPolicyRequest;
use agon_modules::workflows::Workflow;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use axum::http::StatusCode;
use chrono::TimeDelta;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::library_fixtures::{
    list_rules, rule_path, sample_rule,
};
use crate::support::server_properties::signature_check_fixtures::{
    STEP_NAME_PATTERN, create_sample_workflow, discard_change,
    is_new_step_name, read_listing, rename_second_step, sign_as,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const CLIENT_CHANGE_CASES: u32 = 4;
const FORBIDDEN: StatusCode = StatusCode::FORBIDDEN;
const NOT_FOUND: StatusCode = StatusCode::NOT_FOUND;
const RUNNER_SEED: u8 = 61;
const RUNNER_NAME: &str = "build-box";
const PAIRING_CODE_PATTERN: &str = "[A-Z2-9]{8}";
const BLANK_TITLE_PATTERN: &str = "[ \t]{0,6}";
const MOST_PAUSE_SECONDS: i64 = 3_600;
const CANCEL_ACTION: &str = "cancel";
const RETRY_ACTION: &str = "retry";
const REJECT_ACTION: &str = "reject";
const APPROVAL_POLICY_SETTING: &str = "approval-policy";
const PROTECTED_FILES_SETTING: &str = "protected-files";

fn run_action_path(run_uuid: u128, action: &str) -> String {
    format!("/runs/{}/{action}", Uuid::from_u128(run_uuid))
}

fn pairing_action_path(code: &str, action: &str) -> String {
    format!("/pairing/sessions/{code}/{action}")
}

fn workspace_setting_path(workspace_uuid: u128, setting: &str) -> String {
    format!("/workspaces/{}/{setting}", Uuid::from_u128(workspace_uuid))
}

async fn pair_runner(test: &TestServer, account: &Account) -> DeviceIdentity {
    let runner = identity_from_seed(RUNNER_SEED);
    pair_device(test, account, &runner, RUNNER_NAME, DeviceRole::Runner).await;
    runner
}

#[derive(Debug)]
struct ChangeStampCheck {
    is_now: bool,
    is_by_owner: bool,
}

async fn read_stamp(
    test: &TestServer,
    account: &Account,
    workflow: &Workflow,
) -> ChangeStampCheck {
    let listing = read_listing(test, account, workflow.id).await;
    ChangeStampCheck {
        is_now: listing.changed_at == Some(test.now()),
        is_by_owner: listing.changed_by == Some(account.owner.device_id()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CLIENT_CHANGE_CASES))]

    #[test]
    fn test_change_client_run_property_refuses_runners_before_any_lookup(
        run_uuid in any::<u128>(),
    ) {
        let test = TestServer::start();

        let statuses = block_on(async {
            let account = create_account(&test).await;
            let runner = pair_runner(&test, &account).await;
            let cancel_path = run_action_path(run_uuid, CANCEL_ACTION);
            let retry_path = run_action_path(run_uuid, RETRY_ACTION);
            let cancelled = test.post_empty(&runner, &cancel_path).await;
            let retried = test.post_empty(&runner, &retry_path).await;
            (cancelled.status, retried.status)
        });

        prop_assert_eq!(statuses, (FORBIDDEN, FORBIDDEN));
    }

    #[test]
    fn test_change_client_run_property_reports_unknown_runs_to_clients(
        run_uuid in any::<u128>(),
    ) {
        let test = TestServer::start();

        let statuses = block_on(async {
            let account = create_account(&test).await;
            let cancel_path = run_action_path(run_uuid, CANCEL_ACTION);
            let retry_path = run_action_path(run_uuid, RETRY_ACTION);
            let owner = &account.owner;
            let cancelled = test.post_empty(owner, &cancel_path).await;
            let retried = test.post_empty(owner, &retry_path).await;
            (cancelled.status, retried.status)
        });

        prop_assert_eq!(statuses, (NOT_FOUND, NOT_FOUND));
    }

    #[test]
    fn test_end_pairing_property_refuses_runners_for_both_endings(
        code in PAIRING_CODE_PATTERN,
    ) {
        let test = TestServer::start();

        let statuses = block_on(async {
            let account = create_account(&test).await;
            let runner = pair_runner(&test, &account).await;
            let reject_path = pairing_action_path(&code, REJECT_ACTION);
            let cancel_path = pairing_action_path(&code, CANCEL_ACTION);
            let rejected = test.post_empty(&runner, &reject_path).await;
            let cancelled = test.post_empty(&runner, &cancel_path).await;
            (rejected.status, cancelled.status)
        });

        prop_assert_eq!(statuses, (FORBIDDEN, FORBIDDEN));
    }

    #[test]
    fn test_read_rule_request_property_refuses_blank_titles_everywhere(
        blank_title in BLANK_TITLE_PATTERN,
    ) {
        let test = TestServer::start();
        let rule = sample_rule(&blank_title, true);

        let (saved, updated, stored) = block_on(async {
            let account = create_account(&test).await;
            let request = SaveRuleRequest { rule: rule.clone() };
            let path = rule_path(rule.id);
            let saved = test.post(&account.owner, RULES, &request).await;
            let updated = test.put(&account.owner, &path, &request).await;
            (saved.status, updated.status, list_rules(&test, &account).await)
        });

        prop_assert!(saved.is_client_error(), "{}", saved);
        prop_assert_eq!(updated, saved);
        prop_assert!(stored.is_empty());
    }

    #[test]
    fn test_change_policies_property_refuses_other_workspaces(
        workspace_uuid in any::<u128>(),
    ) {
        let test = TestServer::start();

        let statuses = block_on(async {
            let account = create_account(&test).await;
            let policy = ChangeWorkspaceApprovalPolicyRequest {
                approval_policy: ApprovalPolicy::AskBeforeRiskyActions, proof: None, };
            let files = SetProtectedFilesRequest {
                protected_files: ProtectedFiles::default(), proof: None, };
            let policy_path = workspace_setting_path(
                workspace_uuid,
                APPROVAL_POLICY_SETTING,
            );
            let files_path = workspace_setting_path(
                workspace_uuid,
                PROTECTED_FILES_SETTING,
            );
            let policy_answer =
                test.put(&account.owner, &policy_path, &policy).await;
            let files_answer =
                test.put(&account.owner, &files_path, &files).await;
            (policy_answer.status, files_answer.status)
        });

        prop_assert_eq!(statuses, (FORBIDDEN, FORBIDDEN));
    }

    #[test]
    fn test_apply_stamped_change_property_stamps_every_workflow_change(
        step_name in STEP_NAME_PATTERN,
        pause_seconds in 1..MOST_PAUSE_SECONDS,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let pause = TimeDelta::seconds(pause_seconds);

        let stamps = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            let mut stamps = vec![read_stamp(&test, &account, &created).await];
            sign_as(&test, &account.owner, &created).await;
            test.clock.advance(pause);
            rename_second_step(&test, &account, &created, &step_name).await;
            stamps.push(read_stamp(&test, &account, &created).await);
            test.clock.advance(pause);
            discard_change(&test, &account, created.id).await;
            stamps.push(read_stamp(&test, &account, &created).await);
            stamps
        });

        for stamp in stamps {
            prop_assert!(stamp.is_now, "{:?}", stamp);
            prop_assert!(stamp.is_by_owner, "{:?}", stamp);
        }
    }
}
