use std::net::{Ipv4Addr, TcpListener};

use proptest::prelude::*;
use serde_json::Value;

use crate::support::free_port::pick_free_port;
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_loopback_health,
};
use crate::support::hosting_steps::{
    HEALTHY_ANSWER_START, create_hosted_account, hosted_server_files,
    read_status, start_hosting_device,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const PORT_REFUSAL_START: &str = "the app server cannot listen on port ";
const PORT_TAKEN_TEXT: &str = "already in use";

#[derive(Debug)]
struct TakenPort {
    port: u16,
    device: TestDevice,
    occupier: TcpListener,
}

fn take_a_port() -> Result<TakenPort, TestCaseError> {
    let port = pick_free_port().map_err(fail)?;
    let occupier =
        TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(fail)?;
    let device = TestDevice::start_hosting_on(port).map_err(fail)?;
    Ok(TakenPort {
        port,
        device,
        occupier,
    })
}

fn read_refusal(device: &TestDevice) -> Result<String, TestCaseError> {
    match create_hosted_account(device) {
        Ok(account) => Err(fail(format!("hosting succeeded: {account}"))),
        Err(problem) => Ok(problem),
    }
}

proptest! {
    #![proptest_config(heavy_cases(2))]

    #[test]
    fn test_bind_hosted_listener_property_answers_health_on_the_chosen_port(
        request_count in 1_usize..4,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;

        for _ in 0..request_count {
            let answer = read_loopback_health(hosting.port).map_err(fail)?;
            prop_assert!(answer.starts_with(HEALTHY_ANSWER_START), "{answer}");
        }
    }

    #[test]
    fn test_bind_hosted_listener_property_a_freed_port_hosts_after_refusal(
        refusal_count in 1_usize..3,
    ) {
        let taken = take_a_port()?;

        for _ in 0..refusal_count {
            read_refusal(&taken.device)?;
            let present: Vec<_> = hosted_server_files(&taken.device)
                .into_iter()
                .filter(|path| path.exists())
                .collect();
            prop_assert!(present.is_empty(), "{present:?}");
        }
        drop(taken.occupier);
        let hosted = create_hosted_account(&taken.device);
        let answer = read_loopback_health(taken.port);

        prop_assert!(hosted.is_ok(), "{hosted:?}");
        let answer = answer.map_err(fail)?;
        prop_assert!(answer.starts_with(HEALTHY_ANSWER_START), "{answer}");
    }

    #[test]
    fn test_describe_unavailable_port_property_names_the_port(
        _round in 0_u8..3,
    ) {
        let taken = take_a_port()?;

        let refusal = read_refusal(&taken.device)?;

        let expected_start = format!("{PORT_REFUSAL_START}{}: ", taken.port);
        prop_assert!(refusal.starts_with(&expected_start), "{refusal}");
    }

    #[test]
    fn test_describe_unavailable_port_property_carries_the_system_reason(
        _round in 0_u8..3,
    ) {
        let taken = take_a_port()?;

        let refusal = read_refusal(&taken.device)?;

        let reason = refusal.split_once(": ").map(|(_, reason)| reason);
        let reason = reason.unwrap_or_default().to_lowercase();
        prop_assert!(reason.contains(PORT_TAKEN_TEXT), "{refusal}");
    }

    #[test]
    fn test_describe_unavailable_port_property_repeats_the_same_refusal(
        attempt_count in 2_usize..5,
    ) {
        let taken = take_a_port()?;

        let first = read_refusal(&taken.device)?;
        for _ in 1..attempt_count {
            let again = read_refusal(&taken.device)?;
            prop_assert_eq!(&again, &first);
        }
        let status = read_status(&taken.device).map_err(fail)?;

        prop_assert_eq!(&status["hosted_server_address"], &Value::Null);
    }
}
