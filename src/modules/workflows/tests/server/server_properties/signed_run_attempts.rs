use agon_modules::workflows::Workflow;
use axum::http::StatusCode;

use crate::support::server_properties::fixtures::Account;
use crate::support::server_properties::signature_check_fixtures::{
    discard_change, plan_workflow_task, rename_second_step, start_run,
};
use crate::support::server_properties::test_client::TestServer;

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
