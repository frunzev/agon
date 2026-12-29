use orchestration_api::work::RunAssignment;
use orchestration_security::identity::DeviceIdentity;

use crate::claim_fixtures::claim;
use crate::test_client::TestServer;

pub async fn claim_in_order_then_by_all(
    test: &TestServer,
    runners: &[DeviceIdentity],
    claim_order: &[usize],
) -> Vec<RunAssignment> {
    let mut claimers = Vec::new();
    for runner_position in claim_order {
        claimers.push(&runners[runner_position % runners.len()]);
    }
    claimers.extend(runners);
    let mut assignments = Vec::new();
    for runner in claimers {
        assignments.extend(claim(test, runner).await.assignment);
    }
    assignments
}
