use agon_modules::tasks::ApprovalRequest;

use crate::approve_request::server::finished_run_properties::approval_ending_support::{
    RunEnding, ask_while_running, end_run,
};
use crate::support::server_properties::run_fixtures::ClaimedRun;
use crate::support::server_properties::test_client::TestServer;

pub async fn ask_then_end_run(
    test: &TestServer,
    summary: &str,
    ending: RunEnding,
) -> (ClaimedRun, ApprovalRequest) {
    let (claimed, approval) = ask_while_running(test, summary).await;
    end_run(test, &claimed, ending).await;
    (claimed, approval)
}
