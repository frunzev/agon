use agon_modules::tasks::Run;
use agon_modules::workflows::Workflow;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::server::server_properties::signed_run_attempts::start_run_then_discard_edit;
use crate::support::server_properties::fixtures::{Account, create_account};
use crate::support::server_properties::signature_check_fixtures::{
    STEP_NAME_PATTERN, create_sample_workflow, discard_change,
    is_new_step_name, plan_workflow_task, read_listing, rename_second_step,
    sign_as, sign_in_legacy_format, start_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const SIGNATURE_CASES: u32 = 6;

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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SIGNATURE_CASES))]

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
    fn test_read_signature_state_property_a_legacy_document_never_counts(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let legacy = sign_as_owner_in_legacy_format(&test);
        let (run_status, discard_status) =
            block_on(start_run_then_discard_edit(
                &legacy.server,
                &legacy.account,
                &legacy.signed,
                &step_name,
            ));

        prop_assert_eq!(run_status, StatusCode::CONFLICT);
        prop_assert_eq!(discard_status, StatusCode::CONFLICT);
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

    #[test]
    fn test_signed_workflow_property_an_edited_workflow_runs_as_signed(
        step_name in STEP_NAME_PATTERN,
    ) {
        prop_assume!(is_new_step_name(&step_name));
        let test = TestServer::start();
        let (signed, run) = block_on(async {
            let account = create_account(&test).await;
            let created = create_sample_workflow(&test, &account).await;
            let signed = sign_as(&test, &account.owner, &created).await;
            rename_second_step(&test, &account, &signed, &step_name).await;
            let runs_path =
                plan_workflow_task(&test, &account, signed.id).await;
            let started = test.post_empty(&account.owner, &runs_path).await;
            (signed, started.json::<Run>())
        });

        let mut signed_names = Vec::new();
        for agent in &signed.agents {
            signed_names.push(agent.name.clone());
        }
        let mut run_names = Vec::new();
        for step in &run.steps {
            run_names.push(step.name.clone());
        }
        prop_assert_eq!(run_names, signed_names);
    }
}
