use orchestration_core::approval::ApprovalRequest;

use crate::finished_run_properties::approval_ending_support::{
    RunEnding, ask_while_running, end_run,
};
use crate::run_fixtures::ClaimedRun;
use crate::test_client::TestServer;

pub async fn ask_then_end_run(
    test: &TestServer,
    summary: &str,
    ending: RunEnding,
) -> (ClaimedRun, ApprovalRequest) {
    let (claimed, approval) = ask_while_running(test, summary).await;
    end_run(test, &claimed, ending).await;
    (claimed, approval)
}
