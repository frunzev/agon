use agon_modules::tasks::RunAssignment;
use agon_shared::encryption::DeviceIdentity;

use crate::support::server_properties::claim_fixtures::claim;
use crate::support::server_properties::test_client::TestServer;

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
