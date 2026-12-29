use orchestration_security::pairing::PairingCode;

use crate::support::hosting_steps::{
    HostingDevice, NO_SERVER_ACCEPTED_CODE, read_hosted_address,
    start_hosting_device,
};
use crate::support::pairing_steps::{
    check_join_is_approved, join_at_address, join_on_local_network,
    start_pairing_or_panic,
};
use crate::support::test_device::TestDevice;

fn start_hosting_and_joining() -> (HostingDevice, TestDevice) {
    let hosting = start_hosting_device();
    let Ok(hosting) = hosting else {
        panic!("the device hosts the app server: {hosting:?}");
    };
    let Ok(joining) = TestDevice::start() else {
        panic!("the joining device starts");
    };
    (hosting, joining)
}

#[test]
fn test_join_with_code_property_a_wrong_code_finds_no_server() {
    let (hosting, joining) = start_hosting_and_joining();
    let (_session, _code) = start_pairing_or_panic(&hosting.device);
    let Ok(unissued_code) = PairingCode::generate() else {
        panic!("a code is generated");
    };

    let joined = join_on_local_network(&joining, &unissued_code.display());

    assert_eq!(joined, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
}

#[test]
fn test_join_with_code_property_an_explicit_address_still_joins() {
    let (hosting, joining) = start_hosting_and_joining();
    let Ok(address) = read_hosted_address(&hosting.device) else {
        panic!("the hosted address is known");
    };
    let (session, code) = start_pairing_or_panic(&hosting.device);

    let joined = join_at_address(&joining, &address, &code);
    assert!(joined.is_ok(), "{joined:?}");
    check_join_is_approved(
        &hosting.device,
        &joining,
        &session,
        &hosting.account,
    );
}
