use std::time::Duration;

use orchestration_node::server_address::ServerAddress;
use serde_json::{Value, json};

use crate::support::code_join_retries::{
    ask_until_a_server_answers, ask_until_the_board_answers,
};
use crate::support::hosting_steps::{NO_SERVER_ACCEPTED_CODE, read_status};
use crate::support::pairing_steps::{
    check_join_is_approved, join_on_local_network, start_pairing_or_panic,
};
use crate::support::public_board_turn::wait_for_public_board_turn;
use crate::support::reachable_workspace::{
    prepare_workspace_with, start_reachable_workspace,
};
use crate::support::rendezvous_lookup::{
    generate_unissued_code, look_up_code,
};
use crate::support::test_device::{TestDevice, read_text};
use crate::support::waiting::wait_for;

const PUBLISHING_LIMIT: Duration = Duration::from_secs(60);

fn start_device_crossing_networks() -> TestDevice {
    match TestDevice::start_crossing_networks() {
        Ok(device) => device,
        Err(problem) => panic!("the device starts: {problem}"),
    }
}

fn start_published_pairing_or_panic(device: &TestDevice) -> (Value, String) {
    let published = wait_for(PUBLISHING_LIMIT, "a published code", || {
        let (session, code) = start_pairing_or_panic(device);
        let is_published = session["rendezvous_problem"].is_null();
        Ok(is_published.then_some((session, code)))
    });
    match published {
        Ok(session_and_code) => session_and_code,
        Err(problem) => panic!("the code is published: {problem}"),
    }
}

#[test]
fn test_join_with_code_property_the_code_alone_joins_from_another_network() {
    let _board_turn = wait_for_public_board_turn();

    let workspace = prepare_workspace_with(start_device_crossing_networks());
    let joining = start_device_crossing_networks();
    let (session, code) = start_published_pairing_or_panic(&workspace.device);
    let starting_status = read_status(&workspace.device);

    let joined =
        ask_until_the_board_answers(|| join_on_local_network(&joining, &code));
    assert!(joined.is_ok(), "{joined:?}");
    check_join_is_approved(
        &workspace.device,
        &joining,
        &session,
        &workspace.account,
    );
    let joined_status = read_status(&joining);
    let record_after_use = ask_until_the_board_answers(|| look_up_code(&code));

    let rendezvous_problem =
        starting_status.map(|status| status["rendezvous_problem"].clone());
    assert_eq!(rendezvous_problem, Ok(Value::Null));
    assert_eq!(session.get("rendezvous_problem"), Some(&Value::Null));
    let joined_address =
        joined_status.and_then(|status| read_text(&status, "/server_address"));
    assert_eq!(joined_address, Ok(workspace.server.address.clone()));
    assert_eq!(record_after_use, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
}

#[test]
fn test_join_with_code_property_a_wrong_code_finds_no_server() {
    let _board_turn = wait_for_public_board_turn();

    let joining = start_device_crossing_networks();
    let Ok(unissued_code) = generate_unissued_code() else {
        panic!("a code is generated");
    };

    let joined = ask_until_the_board_answers(|| {
        join_on_local_network(&joining, &unissued_code)
    });

    assert_eq!(joined, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
}

#[test]
fn test_cancel_pairing_property_the_published_record_is_withdrawn() {
    let _board_turn = wait_for_public_board_turn();

    let workspace = prepare_workspace_with(start_device_crossing_networks());
    let (session, code) = start_published_pairing_or_panic(&workspace.device);

    let record_before = ask_until_a_server_answers(|| look_up_code(&code));
    let cancelled = workspace.device.run(&json!({
        "command": "cancel_pairing",
        "code": session["code"],
    }));
    let record_after = ask_until_the_board_answers(|| look_up_code(&code));

    let expected = ServerAddress::Web(workspace.server.address.clone());
    assert_eq!(record_before, Ok(expected));
    assert_eq!(cancelled, Ok(Value::Null));
    assert_eq!(record_after, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
}

#[test]
fn test_start_pairing_property_a_local_only_device_publishes_nothing() {
    let _board_turn = wait_for_public_board_turn();

    let workspace = start_reachable_workspace();
    let (session, code) = start_pairing_or_panic(&workspace.device);

    let record = ask_until_the_board_answers(|| look_up_code(&code));

    assert_eq!(record, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
    assert_eq!(session.get("rendezvous_problem"), Some(&Value::Null));
}
