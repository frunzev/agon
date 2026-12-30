use std::env;
use std::process::Command;

use agon_modules::devices::{EndpointSecret, PeerError};
use proptest::prelude::*;
use proptest::test_runner::TestRunner;

use crate::link::front_door_properties::courier_properties::{
    COURIER_CASES, MESSAGE, any_two_secrets, open_two,
};
use crate::link::front_door_properties::linked_pair::on_another_network;
use crate::link::front_door_properties::open_sockets::list_own_ips;
use crate::link::front_door_properties::relay_post::RelayPost;
use crate::link::front_door_properties::town::{build_runtime, hear_echo};
use crate::support::error_description::describe;
use crate::support::test_rerun::{is_rerun, rerun_alone};

const WAITING_TEST_NAME: &str = concat!(
    "link::front_door_properties::waiting_place_properties::",
    "test_connect_property_a_courier_waits_where_its_door_waits",
);

fn check_waiting_places(
    secrets: &[EndpointSecret; 2],
) -> Result<(), TestCaseError> {
    let own_ips = build_runtime()?.block_on(async {
        let post = RelayPost::open().await?;
        let [laptop, home] = open_two(&post, secrets, on_another_network())?;
        let link = laptop.dial(&home.address).await?;
        hear_echo(&link, MESSAGE).await?;
        list_own_ips().map_err(PeerError::Socket)
    })?;

    prop_assert!(!own_ips.is_empty());
    for ip in own_ips {
        prop_assert!(ip.is_loopback(), "{ip} is open to other computers");
    }
    Ok(())
}

#[test]
fn test_connect_property_a_courier_waits_where_its_door_waits()
-> Result<(), String> {
    if !is_rerun() {
        let test_program = Command::new(env::current_exe().map_err(describe)?);
        return rerun_alone(test_program, WAITING_TEST_NAME).map(drop);
    }
    let mut runner =
        TestRunner::new(ProptestConfig::with_cases(COURIER_CASES));
    runner
        .run(&any_two_secrets(), |secrets| check_waiting_places(&secrets))
        .map_err(describe)
}
