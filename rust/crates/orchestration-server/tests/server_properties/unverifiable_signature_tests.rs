use axum::http::StatusCode;
use orchestration_core::workflow::Workflow;
use proptest::prelude::*;

use crate::fixtures::{Account, create_account};
use crate::signature_check_fixtures::{
    STEP_NAME_PATTERN, create_sample_workflow, discard_change,
    is_new_step_name, pair_signer, plan_workflow_task, read_listing,
    rename_second_step, sign_as, sign_in_legacy_format,
    sign_on_revoked_device, start_run,
};
use crate::test_client::{TestServer, block_on};

const SIGNATURE_CASES: u32 = 6;
const SIGN_AGAIN_WORD: &str = "sign";

struct UnverifiableSigning {
    server: TestServer,
    account: Account,
    signed: Workflow,
}

fn sign_as_owner_in_legacy_format(test: &TestServer) -> UnverifiableSigning {
    let (account, signed) = block_on(async {
        let account = create_account(test).await;
        let created = create_sample_workflow(test, &account).await;
        let signed = sign_as(test, &account.owner, &created).await;
        (account, signed)
    });
    let server = sign_in_legacy_format(test, &account.owner, &signed);
    UnverifiableSigning {
        server,
        account,
        signed,
    }
}

fn sign_on_revoked_device_then_restart(
    test: &TestServer,
) -> UnverifiableSigning {
    let (account, signed) = block_on(async {
        let account = create_account(test).await;
        let signed = sign_on_revoked_device(test, &account).await;
        (account, signed)
    });
    UnverifiableSigning {
        server: test.restart(),
        account,
        signed,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SIGNATURE_CASES))]

    #[test]
    fn test_restore_signed_version_property_refuses_a_revoked_signers_version(
        step_name in STEP_NAME_PATTERN,
        is_edited in any::<bool>(),
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (status, before, after) = block_on(async {
            let account = create_account(&test).await;
            let signed = sign_on_revoked_device(&test, &account).await;
            if is_edited {
                rename_second_step(&test, &account, &signed, &step_name)
                    .await;
            }
            let before = read_listing(&test, &account, signed.id).await;
            let discarded = discard_change(&test, &account, signed.id).await;
            let after = read_listing(&test, &account, signed.id).await;
            (discarded.status, before, after)
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_restore_signed_version_property_refuses_a_legacy_document(
        step_name in STEP_NAME_PATTERN,
        is_edited in any::<bool>(),
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let legacy = sign_as_owner_in_legacy_format(&test);
        let server = &legacy.server;
        let account = &legacy.account;
        let workflow_id = legacy.signed.id;
        let (status, before, after) = block_on(async {
            if is_edited {
                rename_second_step(server, account, &legacy.signed, &step_name)
                    .await;
            }
            let before = read_listing(server, account, workflow_id).await;
            let discarded = discard_change(server, account, workflow_id).await;
            let after = read_listing(server, account, workflow_id).await;
            (discarded.status, before, after)
        });

        prop_assert_eq!(status, StatusCode::CONFLICT);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_restore_signed_version_property_a_refusal_says_to_sign_again(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (workflow_name, message) = block_on(async {
            let account = create_account(&test).await;
            let signed = sign_on_revoked_device(&test, &account).await;
            rename_second_step(&test, &account, &signed, &step_name).await;
            let discarded = discard_change(&test, &account, signed.id).await;
            (signed.name, discarded.error_message())
        });

        prop_assert!(message.contains(&workflow_name), "{message}");
        prop_assert!(message.contains(SIGN_AGAIN_WORD), "{message}");
    }

    #[test]
    fn test_restore_signed_version_property_restores_a_version_that_verifies(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (status, signed, listed) = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            let signer = pair_signer(&test, &account).await;
            let signed = sign_as(&test, &signer.identity, &created).await;
            rename_second_step(&test, &account, &signed, &step_name).await;
            let discarded = discard_change(&test, &account, signed.id).await;
            let listed = read_listing(&test, &account, signed.id).await;
            (discarded.status, signed, listed)
        });

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert_eq!(listed.workflow, signed);
    }

    #[test]
    fn test_read_signature_state_property_a_revoked_signer_never_counts(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (run_status, discard_status) = block_on(async {
            let account = create_account(&test).await;
            let signed = sign_on_revoked_device(&test, &account).await;
            let runs_path =
                plan_workflow_task(&test, &account, signed.id).await;
            let run_status = start_run(&test, &account, &runs_path).await;
            rename_second_step(&test, &account, &signed, &step_name).await;
            let discarded = discard_change(&test, &account, signed.id).await;
            (run_status, discarded.status)
        });

        prop_assert_eq!(run_status, StatusCode::CONFLICT);
        prop_assert_eq!(discard_status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_read_signature_state_property_a_legacy_document_never_counts(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let legacy = sign_as_owner_in_legacy_format(&test);
        let server = &legacy.server;
        let account = &legacy.account;
        let workflow_id = legacy.signed.id;
        let (run_status, discard_status) = block_on(async {
            let runs_path =
                plan_workflow_task(server, account, workflow_id).await;
            let run_status = start_run(server, account, &runs_path).await;
            rename_second_step(server, account, &legacy.signed, &step_name)
                .await;
            let discarded = discard_change(server, account, workflow_id).await;
            (run_status, discarded.status)
        });

        prop_assert_eq!(run_status, StatusCode::CONFLICT);
        prop_assert_eq!(discard_status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_read_signature_state_property_a_live_signer_counts(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (run_status, discard_status) = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            let signer = pair_signer(&test, &account).await;
            let signed = sign_as(&test, &signer.identity, &created).await;
            let runs_path =
                plan_workflow_task(&test, &account, signed.id).await;
            let run_status = start_run(&test, &account, &runs_path).await;
            rename_second_step(&test, &account, &signed, &step_name).await;
            let discarded = discard_change(&test, &account, signed.id).await;
            (run_status, discarded.status)
        });

        prop_assert_eq!(run_status, StatusCode::CREATED);
        prop_assert_eq!(discard_status, StatusCode::OK);
    }

    #[test]
    fn test_signed_workflow_property_signing_again_reopens_runs(
        is_revoked in any::<bool>(),
    ) {
        let test = TestServer::start();
        let unverifiable = if is_revoked {
            sign_on_revoked_device_then_restart(&test)
        } else {
            sign_as_owner_in_legacy_format(&test)
        };
        let server = &unverifiable.server;
        let account = &unverifiable.account;
        let signed = &unverifiable.signed;
        let (refused_status, started_status) = block_on(async {
            let runs_path =
                plan_workflow_task(server, account, signed.id).await;
            let refused = start_run(server, account, &runs_path).await;
            sign_as(server, &account.owner, signed).await;
            let started = start_run(server, account, &runs_path).await;
            (refused, started)
        });

        prop_assert_eq!(refused_status, StatusCode::CONFLICT);
        prop_assert_eq!(started_status, StatusCode::CREATED);
    }

    #[test]
    fn test_signed_workflow_property_an_edit_blocks_runs_until_signed(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (edited_status, signed_status) = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            let signed = sign_as(&test, &account.owner, &created).await;
            let runs_path =
                plan_workflow_task(&test, &account, signed.id).await;
            let edited =
                rename_second_step(&test, &account, &signed, &step_name)
                    .await;
            let edited_status = start_run(&test, &account, &runs_path).await;
            sign_as(&test, &account.owner, &edited).await;
            let signed_status = start_run(&test, &account, &runs_path).await;
            (edited_status, signed_status)
        });

        prop_assert_eq!(edited_status, StatusCode::CONFLICT);
        prop_assert_eq!(signed_status, StatusCode::CREATED);
    }

    #[test]
    fn test_signed_workflow_property_a_never_signed_workflow_never_starts(
        step_name in STEP_NAME_PATTERN,
        is_edited in any::<bool>(),
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let run_status = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            if is_edited {
                rename_second_step(&test, &account, &created, &step_name)
                    .await;
            }
            let runs_path =
                plan_workflow_task(&test, &account, created.id).await;
            start_run(&test, &account, &runs_path).await
        });

        prop_assert_eq!(run_status, StatusCode::CONFLICT);
    }
}
