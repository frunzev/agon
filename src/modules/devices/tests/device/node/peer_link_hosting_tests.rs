use std::net::{Ipv4Addr, TcpListener};
use std::thread;

use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::hosting_properties::hosting_desk::read_hosted_peer_address;
use crate::support::hosting_steps::{
    create_hosted_account, hosted_server_files, read_hosted_address,
    read_server_identity, read_status, start_hosting_device,
};
use crate::support::pairing_steps::{join_at_address, start_pairing_or_panic};
use crate::support::server_access::{check_health_as, use_peer_server};
use crate::support::test_device::TestDevice;

const NOT_FOUND_ANSWER: &str = "the app server answered 404";
const SMALL_STACK_SIZE: usize = 128 * 1024;

#[test]
fn test_create_hosted_account_property_the_api_answers_over_the_peer_link() {
    let Ok(hosting) = start_hosting_device() else {
        panic!("the device hosts the app server");
    };
    let Ok(address) = read_hosted_peer_address(&hosting.device) else {
        panic!("the status names the hosted peer address");
    };
    let Ok(caller_secret) = hosting.device.load_peer_secret() else {
        panic!("the hosting device keeps its peer secret");
    };

    let health = check_health_as(&hosting.device, &address);
    let unknown_join =
        use_peer_server(&caller_secret, &address, async |server| {
            server.read_join_status(Uuid::new_v4()).await
        });

    assert_eq!(health, Ok(()));
    let problem = unknown_join.err().unwrap_or_default();
    assert!(problem.starts_with(NOT_FOUND_ANSWER), "{problem}");
}

#[test]
fn test_forget_this_device_property_the_hosting_device_stops_its_server() {
    let Ok(hosting) = start_hosting_device() else {
        panic!("the device hosts the app server");
    };
    let address_before = read_hosted_address(&hosting.device);
    let Ok(peer_address) = read_hosted_peer_address(&hosting.device) else {
        panic!("the status names the hosted peer address");
    };
    let Ok(caller_secret) = hosting.device.load_peer_secret() else {
        panic!("the hosting device keeps its peer secret");
    };

    let forgotten = hosting
        .device
        .run(&json!({ "command": "forget_this_device" }));
    let status = read_status(&hosting.device);
    let health_after =
        use_peer_server(&caller_secret, &peer_address, async |server| {
            server.check_health().await
        });
    let port_was_free =
        TcpListener::bind((Ipv4Addr::LOCALHOST, hosting.port)).is_ok();
    let files_left: Vec<_> = hosted_server_files(&hosting.device)
        .into_iter()
        .filter(|path| path.exists())
        .collect();
    let hosted_again = create_hosted_account(&hosting.device);
    let address_after = read_hosted_address(&hosting.device);

    assert_eq!(forgotten, Ok(Value::Null));
    let Ok(status) = status else {
        panic!("the status answers after forgetting: {status:?}");
    };
    assert_eq!(status["hosted_server_address"], Value::Null);
    assert_eq!(status["account"], Value::Null);
    assert!(health_after.is_err(), "{health_after:?}");
    assert!(port_was_free);
    assert!(files_left.is_empty(), "{files_left:?}");
    assert!(hosted_again.is_ok(), "{hosted_again:?}");
    assert_ne!(
        read_server_identity(address_after),
        read_server_identity(address_before)
    );
}

#[test]
fn test_handle_command_property_a_small_calling_stack_still_joins() {
    let Ok(hosting) = start_hosting_device() else {
        panic!("the device hosts the app server");
    };
    let Ok(joining) = TestDevice::start() else {
        panic!("the joining device starts");
    };
    let Ok(address) = read_hosted_address(&hosting.device) else {
        panic!("the status names the hosted address");
    };
    let (_session, code) = start_pairing_or_panic(&hosting.device);

    let joined = thread::scope(|scope| {
        let small_stack = thread::Builder::new().stack_size(SMALL_STACK_SIZE);
        let joining_thread = small_stack.spawn_scoped(scope, || {
            join_at_address(&joining, &address, &code)
        });
        joining_thread.map(thread::ScopedJoinHandle::join)
    });

    let Ok(Ok(joined)) = joined else {
        panic!("the joining thread finishes");
    };
    assert!(joined.is_ok(), "{joined:?}");
}
