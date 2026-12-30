use std::thread;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::property_failure::fail;
use crate::support::runner_launch_properties::engine_desk::{
    CLAIM_PATH, RUNNER_LIMIT,
};
use crate::support::runner_launch_properties::launch_desk::{
    LAUNCH_CASES, LaunchDesk, SILENCE_LIMIT, ask_live_host,
    ask_live_host_patiently, local_settings, open_launch_desk, pair_an_asker,
    unknown_run_refusal, wait_for_first_heartbeat, wait_for_own_address,
};
use crate::support::test_device::DEFAULT_DEVICE_ROLE;
use crate::support::test_server::TestServer;
use crate::support::waiting::wait_for;

const LABEL_PATTERN: &str = "[a-z][a-z0-9]{0,7}";
const MOST_SLOTS: u32 = 8;
const MOST_PARALLEL_COMMANDS: usize = 6;

fn open_runner_desk() -> Result<LaunchDesk, TestCaseError> {
    open_launch_desk(&local_settings(&[], 1), DEFAULT_DEVICE_ROLE)
        .map_err(fail)
}

fn read_first_heartbeat_of(
    labels: &[String],
    slot_capacity: u32,
) -> Result<Value, TestCaseError> {
    let settings = local_settings(labels, slot_capacity);
    let desk =
        open_launch_desk(&settings, DEFAULT_DEVICE_ROLE).map_err(fail)?;
    wait_for_first_heartbeat(&desk.server).map_err(fail)
}

fn count_claims(server: &TestServer) -> usize {
    let mut claim_count = 0;
    for request in server.recorded_requests() {
        if request.path == CLAIM_PATH {
            claim_count += 1;
        }
    }
    claim_count
}

fn send_in_parallel(desk: &LaunchDesk, command_count: usize) -> Vec<bool> {
    let status = json!({ "command": "status" });
    thread::scope(|scope| {
        let mut sendings = Vec::new();
        for _ in 0..command_count {
            sendings.push(scope.spawn(|| desk.device.run(&status).is_ok()));
        }
        let mut outcomes = Vec::new();
        for sending in sendings {
            outcomes.push(sending.join().unwrap_or(false));
        }
        outcomes
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LAUNCH_CASES))]

    #[test]
    fn test_runner_handle_start_property_announces_itself_at_once(
        slot_capacity in 1..MOST_SLOTS,
    ) {
        let heartbeat = read_first_heartbeat_of(&[], slot_capacity)?;

        prop_assert_eq!(&heartbeat["slots_busy"], &json!(0));
        prop_assert_eq!(&heartbeat["offers"], &json!(["local_process"]));
    }

    #[test]
    fn test_runner_handle_start_property_the_live_host_answers(
        number in any::<u128>(),
    ) {
        let desk = open_runner_desk()?;
        let asker_secret = pair_an_asker(&desk).map_err(fail)?;
        let address = wait_for_own_address(&desk.device).map_err(fail)?;

        let reply = ask_live_host_patiently(&asker_secret, &address, number)
            .map_err(fail)?;

        prop_assert_eq!(reply, unknown_run_refusal(number));
    }

    #[test]
    fn test_runner_handle_start_property_claims_follow_the_heartbeat(
        _seed in any::<u8>(),
    ) {
        let desk = open_runner_desk()?;

        wait_for_first_heartbeat(&desk.server).map_err(fail)?;
        let claimed = wait_for(RUNNER_LIMIT, "a claim", || {
            Ok((count_claims(&desk.server) > 0).then_some(()))
        });

        prop_assert_eq!(claimed, Ok(()));
    }

    #[test]
    fn test_runner_launcher_stop_property_dropping_ends_the_live_host(
        number in any::<u128>(),
    ) {
        let desk = open_runner_desk()?;
        let asker_secret = pair_an_asker(&desk).map_err(fail)?;
        let LaunchDesk { server, device } = desk;
        let address = wait_for_own_address(&device).map_err(fail)?;
        let served = ask_live_host_patiently(&asker_secret, &address, number);
        prop_assert_eq!(served.map_err(fail)?, unknown_run_refusal(number));

        drop(device);
        let after_stop = ask_live_host(
            &asker_secret,
            &address,
            number,
            SILENCE_LIMIT,
        );

        prop_assert!(after_stop.is_err(), "{:?}", after_stop);
        drop(server);
    }

    #[test]
    fn test_configure_for_device_property_heartbeats_carry_the_labels(
        labels in prop::collection::vec(LABEL_PATTERN, 0..4),
    ) {
        let heartbeat = read_first_heartbeat_of(&labels, 1)?;

        prop_assert_eq!(&heartbeat["labels"], &json!(labels));
    }

    #[test]
    fn test_configure_for_device_property_heartbeats_count_the_slots(
        slot_capacity in 1..MOST_SLOTS,
    ) {
        let heartbeat = read_first_heartbeat_of(&[], slot_capacity)?;

        prop_assert_eq!(&heartbeat["slots_total"], &json!(slot_capacity));
    }

    #[test]
    fn test_lock_runner_property_parallel_commands_all_get_replies(
        command_count in 2..=MOST_PARALLEL_COMMANDS,
    ) {
        let desk = open_runner_desk()?;

        let outcomes = send_in_parallel(&desk, command_count);

        prop_assert_eq!(outcomes, vec![true; command_count]);
    }
}
