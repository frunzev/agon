use std::collections::BTreeSet;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::json;

use crate::device::local_network_properties::announcing::{
    SERVER_ADDRESS_PROPERTY, SERVER_TAG_PROPERTY,
};
use crate::device::local_network_properties::server_desk::hear_server_when;
use crate::device::restart_reachability_properties::restart_support::read_hosted_ipv4_port;
use crate::support::announcement_watching::{
    AnnouncementBrowser, WatchedAnnouncement,
};
use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_hosted_peer_address, read_own_group,
};
use crate::support::hosting_steps::{HostingDevice, start_hosting_device};
use crate::support::property_failure::fail;

const ANNOUNCEMENT_LIMIT: Duration = Duration::from_secs(60);

fn list_lasting_texts(hosting: &HostingDevice) -> Result<[String; 3], String> {
    let address = read_hosted_peer_address(&hosting.device)?;
    let view = read_own_group(&hosting.device, hosting.port)?;
    let term = view.group.term.ok_or("the group has no term")?;
    Ok([
        term.server_id.0,
        hex::encode(address.endpoint_public_key),
        hex::encode(address.door_public_key),
    ])
}

fn hear_announcement_of(
    hosting: &HostingDevice,
) -> Result<WatchedAnnouncement, String> {
    let port = read_hosted_ipv4_port(&hosting.device)?;
    AnnouncementBrowser::start()?.wait_for_announcement(
        |service| service.get_port() == port,
        ANNOUNCEMENT_LIMIT,
    )
}

proptest! {
    #![proptest_config(heavy_cases(1))]

    #[test]
    fn test_server_announcement_property_a_listener_cannot_follow_the_server(
        restart_count in 1_usize..3,
    ) {
        let mut hosting = start_hosting_device().map_err(fail)?;
        let lasting_texts = list_lasting_texts(&hosting).map_err(fail)?;
        let mut heard_texts = BTreeSet::new();

        for round in 0..=restart_count {
            if round > 0 {
                hosting.device =
                    hosting.device.stop_and_start_again().map_err(fail)?;
            }
            let heard = hear_announcement_of(&hosting).map_err(fail)?;

            for text in heard.list_texts() {
                for lasting_text in &lasting_texts {
                    prop_assert!(!text.contains(lasting_text), "{}", text);
                }
                let is_new = heard_texts.insert(text.clone());
                prop_assert!(is_new, "heard again: {}", text);
            }
        }
    }

    #[test]
    fn test_keep_callers_known_property_keys_are_told_only_while_a_code_is_open(
        code_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let server =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;
        let hear_with = |property: &str| {
            hear_server_when(&server, |service| {
                service.get_property(property).is_some()
            })
        };
        let first = hear_with(SERVER_TAG_PROPERTY).map_err(fail)?;
        let mut heard_names = BTreeSet::from([first.full_name]);

        for _ in 0..code_count {
            let session = hosting
                .device
                .run(&json!({ "command": "start_pairing" }))
                .map_err(fail)?;
            let while_open =
                hear_with(SERVER_ADDRESS_PROPERTY).map_err(fail)?;
            hosting
                .device
                .run(&json!({
                    "command": "cancel_pairing",
                    "code": session["code"],
                }))
                .map_err(fail)?;
            let afterwards = hear_with(SERVER_TAG_PROPERTY).map_err(fail)?;

            for name in [while_open.full_name, afterwards.full_name] {
                let is_new = heard_names.insert(name.clone());
                prop_assert!(is_new, "heard again: {}", name);
            }
        }
    }
}
