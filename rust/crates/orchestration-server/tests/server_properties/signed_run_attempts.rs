use axum::http::StatusCode;
use orchestration_core::workflow::Workflow;

use crate::fixtures::{Account, create_account};
use crate::signature_check_fixtures::{
    create_sample_workflow, discard_change, pair_signer, plan_workflow_task,
    rename_second_step, sign_as, sign_on_revoked_device, start_run,
};
use crate::test_client::{TestServer, block_on};

pub async fn sign_with_live_signer(
    test: &TestServer,
    account: &Account,
) -> Workflow {
    let created = create_sample_workflow(test, account).await;
    let signer = pair_signer(test, account).await;
    sign_as(test, &signer.identity, &created).await
}

pub async fn start_run_then_discard_edit(
    server: &TestServer,
    account: &Account,
    signed: &Workflow,
    step_name: &str,
) -> (StatusCode, StatusCode) {
    let runs_path = plan_workflow_task(server, account, signed.id).await;
    let run_status = start_run(server, account, &runs_path).await;
    rename_second_step(server, account, signed, step_name).await;
    let discarded = discard_change(server, account, signed.id).await;
    (run_status, discarded.status)
}

#[derive(Clone, Copy, Debug)]
pub enum SigningDevice {
    Revoked,
    Live,
}

pub fn start_run_then_discard_edit_signed_on(
    device: SigningDevice,
    step_name: &str,
) -> (StatusCode, StatusCode) {
    let test = TestServer::start();
    block_on(async {
        let account = create_account(&test).await;
        let signed = match device {
            SigningDevice::Revoked => {
                sign_on_revoked_device(&test, &account).await
            }
            SigningDevice::Live => {
                sign_with_live_signer(&test, &account).await
            }
        };
        start_run_then_discard_edit(&test, &account, &signed, step_name).await
    })
}
