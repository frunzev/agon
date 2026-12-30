use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::code_join_retries::ask_until_a_server_answers;
use crate::support::command_builders::prepare_workspace;
use crate::support::hosting_steps::{
    HostingDevice, read_hosted_address, read_server_identity, read_status,
    start_hosting_device,
};
use crate::support::json_text::read_text;
use crate::support::pairing_code_samples::displayed_code_strategy;
use crate::support::pairing_steps::{join_at_address, join_on_local_network};
use crate::support::property_failure::fail;
use crate::support::test_device::{TestDevice, UNREACHABLE_SERVER_ADDRESS};
use crate::support::test_server::TestServer;

const JOIN_CASES: u32 = 2;
const NO_PENDING_JOIN: &str = "no pairing request from this device is waiting";
const UNREACHABLE_START: &str = "could not reach the app server";
const CLIENT_REFUSAL_START: &str = "the app server answered 4";
const WAITING_STATE: &str = "waiting";

fn start_joining_device() -> Result<TestDevice, TestCaseError> {
    TestDevice::start().map_err(fail)
}

fn start_hosting() -> Result<HostingDevice, TestCaseError> {
    start_hosting_device().map_err(fail)
}

fn read_join_status(device: &TestDevice) -> Result<Value, String> {
    device.run(&json!({ "command": "join_status" }))
}

fn read_pending_join(device: &TestDevice) -> Result<Value, String> {
    let status = read_status(device)?;
    Ok(status["pending_join"].clone())
}

fn read_remembered_server(device: &TestDevice) -> Result<Value, String> {
    let status = read_status(device)?;
    Ok(status["server_address"].clone())
}

fn start_pairing_code(device: &TestDevice) -> Result<String, String> {
    let session = device.run(&json!({ "command": "start_pairing" }))?;
    read_text(&session, "/display_code")
}

#[derive(Debug)]
struct HostedJoin {
    hosting: HostingDevice,
    joining: TestDevice,
    code: String,
    joined: Result<Value, String>,
}

fn join_hosting_device() -> Result<HostedJoin, TestCaseError> {
    let hosting = start_hosting()?;
    let joining = start_joining_device()?;
    let code = start_pairing_code(&hosting.device).map_err(fail)?;
    let joined =
        ask_until_a_server_answers(|| join_on_local_network(&joining, &code));
    Ok(HostedJoin {
        hosting,
        joining,
        code,
        joined,
    })
}

fn check_join_waits(
    joining: &TestDevice,
    code: &str,
) -> Result<(), TestCaseError> {
    let join_status = read_join_status(joining).map_err(fail)?;
    prop_assert_eq!(&join_status["state"], &json!(WAITING_STATE));
    let pending = read_pending_join(joining).map_err(fail)?;
    prop_assert_eq!(&pending["display_code"], &json!(code));
    Ok(())
}

fn check_refused_join(
    joining: &TestDevice,
    joined: Result<Value, String>,
    refusal_start: &str,
) -> Result<(), TestCaseError> {
    let problem = joined.err().unwrap_or_default();
    prop_assert!(problem.starts_with(refusal_start), "{}", problem);
    let join_status = read_join_status(joining);
    prop_assert_eq!(join_status, Err(NO_PENDING_JOIN.to_owned()));
    prop_assert_eq!(read_remembered_server(joining), Ok(Value::Null));
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(JOIN_CASES))]

    #[test]
    fn test_join_server_at_property_an_unreachable_server_leaves_no_join(
        code in displayed_code_strategy(),
    ) {
        let joining = start_joining_device()?;

        let joined =
            join_at_address(&joining, UNREACHABLE_SERVER_ADDRESS, &code);

        check_refused_join(&joining, joined, UNREACHABLE_START)?;
    }

    #[test]
    fn test_join_server_at_property_an_unissued_code_is_refused(
        code in displayed_code_strategy(),
    ) {
        let server = TestServer::start().map_err(fail)?;
        let joining = start_joining_device()?;

        let joined = join_at_address(&joining, &server.address, &code);

        check_refused_join(&joining, joined, CLIENT_REFUSAL_START)?;
    }

    #[test]
    fn test_join_server_at_property_an_issued_code_waits_for_approval(
        lowercase in any::<bool>(),
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let joining = start_joining_device()?;
        let code = start_pairing_code(&prepared.device).map_err(fail)?;
        let typed_code = if lowercase {
            code.to_lowercase()
        } else {
            code.clone()
        };

        let server_address = &prepared.server.address;
        let joined = join_at_address(&joining, server_address, &typed_code)
            .map_err(fail)?;

        prop_assert_eq!(&joined["display_code"], &json!(code));
        check_join_waits(&joining, &code)?;
        prop_assert_eq!(
            read_remembered_server(&joining),
            Ok(json!(prepared.server.address))
        );
    }

    #[test]
    fn test_join_server_by_code_property_finds_the_issuing_hosted_server(
        _seed in any::<u8>(),
    ) {
        let join = join_hosting_device()?;

        prop_assert!(join.joined.is_ok(), "{:?}", join.joined);
        let remembered = read_remembered_server(&join.joining)
            .map(|address| address.as_str().unwrap_or_default().to_owned());
        prop_assert_eq!(
            read_server_identity(remembered),
            read_server_identity(read_hosted_address(&join.hosting.device))
        );
    }

    #[test]
    fn test_join_server_on_local_network_property_shows_the_issued_code(
        _seed in any::<u8>(),
    ) {
        let join = join_hosting_device()?;

        let joined = join.joined.map_err(fail)?;
        prop_assert_eq!(&joined["display_code"], &json!(join.code));
    }

    #[test]
    fn test_wait_for_next_server_property_hands_over_an_announced_server(
        _seed in any::<u8>(),
    ) {
        let join = join_hosting_device()?;

        prop_assert!(join.joined.is_ok(), "{:?}", join.joined);
        check_join_waits(&join.joining, &join.code)?;
    }
}
