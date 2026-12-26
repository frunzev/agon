use crate::support::code_join_retries::ask_until_a_server_answers;
use crate::support::hosting_steps::{
    HostingDevice, read_hosted_address, start_hosting_device,
};
use crate::support::pairing_steps::{
    check_join_is_approved, join_at_address, join_on_local_network,
    start_pairing_or_panic,
};
use crate::support::test_device::TestDevice;

const USED_CODE_REFUSAL: &str = "another device already joined with this code";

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
fn test_join_with_code_property_a_used_code_is_named_as_used() {
    let (hosting, first_joining) = start_hosting_and_joining();
    let Ok(second_joining) = TestDevice::start() else {
        panic!("the second joining device starts");
    };
    let Ok(address) = read_hosted_address(&hosting.device) else {
        panic!("the hosted address is known");
    };
    let (_session, code) = start_pairing_or_panic(&hosting.device);

    let first_join = join_at_address(&first_joining, &address, &code);
    let second_join = ask_until_a_server_answers(|| {
        join_on_local_network(&second_joining, &code)
    });

    assert!(first_join.is_ok(), "{first_join:?}");
    let refusal = second_join.err().unwrap_or_default();
    assert!(refusal.contains(USED_CODE_REFUSAL), "{refusal}");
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
