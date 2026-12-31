use agon_modules::agents::{AgentPlace, choose_place};
use agon_modules::devices::DeviceRole;
use agon_modules::tasks::{HeartbeatRequest, RunnerTarget, Task, TaskStart};
use agon_shared::encryption::DeviceIdentity;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::claim_fixtures::{
    FIRST_RUNNER_SEED, claim,
};
use crate::support::server_properties::fixtures::{
    Account, create_account, create_project, heartbeat_with,
    identity_from_seed, one_agent_task, pair_device, save_task,
    send_heartbeat,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const PLACE_CLAIM_CASES: u32 = 6;
const MAXIMUM_OFFERS: usize = 3;
const RUNNER_SLOTS: u32 = 2;

fn agent_place() -> impl Strategy<Value = AgentPlace> {
    prop_oneof![Just(AgentPlace::Container), Just(AgentPlace::LocalProcess)]
}

fn offering(offers: &[AgentPlace]) -> HeartbeatRequest {
    HeartbeatRequest {
        offers: offers.to_vec(),
        ..heartbeat_with(&[], RUNNER_SLOTS, 0)
    }
}

async fn pair_offering_runners(
    test: &TestServer,
    account: &Account,
    runner_offers: &[Vec<AgentPlace>],
) -> Vec<DeviceIdentity> {
    let mut runners = Vec::new();
    for (position, offers) in (0_u8..).zip(runner_offers) {
        let identity = identity_from_seed(FIRST_RUNNER_SEED + position);
        let name = format!("runner-{position}");
        let role = DeviceRole::Runner;
        pair_device(test, account, &identity, &name, role).await;
        send_heartbeat(test, &identity, &offering(offers)).await;
        runners.push(identity);
    }
    runners
}

async fn queue_placed_task(
    test: &TestServer,
    account: &Account,
    wanted: Option<AgentPlace>,
) {
    let project = create_project(test, account).await;
    let target = RunnerTarget::AnyFreeRunner;
    let task = Task {
        agent_place: wanted,
        ..one_agent_task(project.id, target, None)
    };
    save_task(test, account, task, TaskStart::Now).await;
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PLACE_CLAIM_CASES))]

    #[test]
    fn test_claim_next_run_property_a_runner_takes_what_it_can_place(
        offers in vec(agent_place(), 0..MAXIMUM_OFFERS),
        wanted in proptest::option::of(agent_place()),
    ) {
        let test = TestServer::start();
        let response = block_on(async {
            let account = create_account(&test).await;
            let runner_offers = [offers.clone()];
            let runners =
                pair_offering_runners(&test, &account, &runner_offers).await;
            queue_placed_task(&test, &account, wanted).await;
            claim(&test, &runners[0]).await
        });

        let can_take = choose_place(&offers, wanted).is_some();
        prop_assert_eq!(response.assignment.is_some(), can_take);
    }

    #[test]
    fn test_receive_heartbeat_property_the_runner_lists_what_it_offers(
        offers in vec(agent_place(), 0..MAXIMUM_OFFERS),
    ) {
        let test = TestServer::start();
        let runner = block_on(async {
            let account = create_account(&test).await;
            let identity = identity_from_seed(FIRST_RUNNER_SEED);
            let role = DeviceRole::Runner;
            pair_device(&test, &account, &identity, "box", role).await;
            send_heartbeat(&test, &identity, &offering(&offers)).await
        });

        prop_assert_eq!(runner.offers, offers);
    }
}
