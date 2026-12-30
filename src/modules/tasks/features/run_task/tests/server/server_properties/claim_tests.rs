use agon_modules::devices::DeviceRole;
use agon_modules::tasks::RunnerTarget;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    FIRST_RUNNER_SEED, claim, queue_runs,
};
use crate::support::server_properties::fixtures::{
    create_account, create_project, heartbeat_with, identity_from_seed,
    pair_device, send_heartbeat,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const LABEL_CHOICES: [&str; 3] = ["mac", "gpu", "arm64"];

fn choose_labels(mask: u8) -> Vec<&'static str> {
    LABEL_CHOICES
        .iter()
        .enumerate()
        .filter(|(position, _label)| mask & (1 << position) != 0)
        .map(|(_position, label)| *label)
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_claim_next_run_property_respects_labels_and_free_slots(
        runner_mask in 0_u8..8,
        task_mask in 0_u8..8,
        slots_total in 0_u32..3,
        slots_busy_seed in 0_u32..3,
    ) {
        let slots_busy = slots_busy_seed.min(slots_total);
        let test = TestServer::start();
        let response = block_on(async {
            let account = create_account(&test).await;
            let project = create_project(&test, &account).await;
            let runner = identity_from_seed(FIRST_RUNNER_SEED);
            let role = DeviceRole::Runner;
            pair_device(&test, &account, &runner, "gpu-box", role).await;
            let heartbeat = heartbeat_with(
                &choose_labels(runner_mask),
                slots_total,
                slots_busy,
            );
            send_heartbeat(&test, &runner, &heartbeat).await;
            let required_labels: Vec<String> = choose_labels(task_mask)
                .iter()
                .map(|label| (*label).to_owned())
                .collect();
            let target = RunnerTarget::RunnerWithLabels {
                labels: required_labels,
            };
            queue_runs(&test, &account, project.id, &target, 1).await;
            claim(&test, &runner).await
        });

        let has_labels = task_mask & runner_mask == task_mask;
        let has_free_slot = slots_total > slots_busy;
        prop_assert_eq!(
            response.assignment.is_some(),
            has_labels && has_free_slot
        );
    }
}
