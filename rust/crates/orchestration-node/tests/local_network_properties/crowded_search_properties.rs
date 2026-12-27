use std::collections::BTreeSet;
use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::server_address::ServerAddress;
use proptest::prelude::*;

use crate::local_join_attempt_properties::silent_server::SilentServers;
use crate::local_network_properties::announcing::Announcer;
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::offered_server_properties::{
    announce_into, announce_later,
};
use crate::local_network_properties::search_joining::{
    create_fresh_code, join_once, search_cases,
};
use crate::support::pairing_steps::JOINING_NAME;
use crate::support::test_device::{TestDevice, describe, fail};

const MOST_SERVERS_ASKED_AT_ONCE: usize = 16;
const FEWEST_CROWDING_SERVERS: usize = MOST_SERVERS_ASKED_AT_ONCE + 1;
const SERVER_ANSWER_LIMIT: Duration = Duration::from_secs(5);
const FIRST_LOOK_PAUSE: Duration = Duration::from_secs(4);
const FEWEST_HIDING_SERVERS: usize = 7;
const MOST_HIDING_SERVERS: usize = 8;
const MOST_SILENT_SERVERS: usize = 18;
const MOST_STRANGERS: usize = 4;
const MOST_SEARCHES: usize = 3;
const CODE_GROUP_SEPARATOR: &str = "-";
const LINK_PORT_FILE_NAME: &str = "link-port.json";
const NOT_ANNOUNCED: &str = "the late announcement failed";
const NOT_LOOKED: &str = "the look at the silent servers failed";

fn is_asked_when_late(late: &CountingPeerServer) -> Result<bool, String> {
    let joining = TestDevice::start()?;
    let code = create_fresh_code()?;
    late.expect_visitor(&code)?;

    let (searched, late_announcer) = thread::scope(|scope| {
        let announcing = scope.spawn(|| announce_later(late));
        (join_once(&joining, &code), announcing.join())
    });

    searched?;
    if !matches!(late_announcer, Ok(Ok(_))) {
        return Err(NOT_ANNOUNCED.to_owned());
    }
    Ok(late.count_connections_with_code(&code) == 1)
}

fn is_asked_behind_silence(silent_count: usize) -> Result<bool, String> {
    let late = CountingPeerServer::start()?;
    let _silent_servers = SilentServers::start(silent_count)?;
    is_asked_when_late(&late)
}

fn is_asked_behind_a_false_door() -> Result<bool, String> {
    let late = CountingPeerServer::start()?;
    let stranger = CountingPeerServer::start()?;
    let false_address = ServerAddress::Peer(PeerAddress {
        door_public_key: stranger.peer_address().door_public_key,
        ..late.peer_address()
    });
    let shown_address = false_address.without_direct_addresses().to_string();
    let mut announcer = Announcer::start()?;
    announcer.announce_server_address(&shown_address, stranger.port())?;
    is_asked_when_late(&late)
}

fn start_strangers(
    announcer: &mut Announcer,
    stranger_count: usize,
) -> Result<Vec<CountingPeerServer>, String> {
    let mut strangers = Vec::new();
    for _ in 0..stranger_count {
        let stranger = CountingPeerServer::start()?;
        stranger.expect_visitor(&create_fresh_code()?)?;
        announce_into(announcer, &stranger)?;
        strangers.push(stranger);
    }
    Ok(strangers)
}

fn read_link_port(device: &TestDevice) -> Result<u16, String> {
    let port_path = device.data_directory.path().join(LINK_PORT_FILE_NAME);
    let port_text = fs::read_to_string(port_path).map_err(describe)?;
    port_text.trim().parse().map_err(describe)
}

fn count_asked_so_far(
    silent_servers: &SilentServers,
    caller_port: u16,
    started: Instant,
) -> Result<(usize, Duration), String> {
    thread::sleep(FIRST_LOOK_PAUSE);
    let mut asked_servers = BTreeSet::new();
    for heard in silent_servers.read_heard_datagrams()? {
        if heard.caller.port() == caller_port {
            asked_servers.insert(heard.server_number);
        }
    }
    Ok((asked_servers.len(), started.elapsed()))
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_join_first_accepting_server_property_silence_hides_nobody(
        silent_count in FEWEST_HIDING_SERVERS..=MOST_HIDING_SERVERS,
    ) {
        let mut is_asked = false;
        for _ in 0..MOST_SEARCHES {
            is_asked = is_asked
                || is_asked_behind_silence(silent_count).map_err(fail)?;
        }

        prop_assert!(is_asked);
    }

    #[test]
    fn test_join_first_accepting_server_property_few_are_asked_at_once(
        silent_count in FEWEST_CROWDING_SERVERS..=MOST_SILENT_SERVERS,
    ) {
        let silent_servers =
            SilentServers::start(silent_count).map_err(fail)?;
        let joining = TestDevice::start().map_err(fail)?;
        let caller_port = read_link_port(&joining).map_err(fail)?;
        let code = create_fresh_code().map_err(fail)?;

        let started = Instant::now();
        let (searched, first_look) = thread::scope(|scope| {
            let looking = scope.spawn(|| {
                count_asked_so_far(&silent_servers, caller_port, started)
            });
            (join_once(&joining, &code), looking.join())
        });

        searched.map_err(fail)?;
        let first_look =
            first_look.unwrap_or_else(|_| Err(NOT_LOOKED.to_owned()));
        let (asked_count, looked_after) = first_look.map_err(fail)?;
        prop_assume!(looked_after < SERVER_ANSWER_LIMIT);
        prop_assert!(asked_count <= MOST_SERVERS_ASKED_AT_ONCE);
    }

    #[test]
    fn test_visit_local_server_property_no_stranger_hears_the_code(
        silent_count in 1..=MOST_STRANGERS,
        stranger_count in 1..=MOST_STRANGERS,
    ) {
        let silent_servers =
            SilentServers::start(silent_count).map_err(fail)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        let strangers = start_strangers(&mut announcer, stranger_count)
            .map_err(fail)?;
        let joining = TestDevice::start().map_err(fail)?;
        let code = create_fresh_code().map_err(fail)?;

        join_once(&joining, &code).map_err(fail)?;

        for stranger in &strangers {
            prop_assert_eq!(stranger.count_connections(), 0);
        }
        let heard = silent_servers.read_heard_datagrams().map_err(fail)?;
        prop_assume!(!heard.is_empty());
        let wire_code = code.replace(CODE_GROUP_SEPARATOR, "");
        for datagram in &heard {
            let heard_text = String::from_utf8_lossy(&datagram.bytes);
            for secret in [code.as_str(), wire_code.as_str(), JOINING_NAME] {
                prop_assert!(!heard_text.contains(secret));
            }
        }
    }

    #[test]
    fn test_next_server_address_property_a_false_door_key_hides_nobody(
        _round in 0_u8..1,
    ) {
        let mut is_asked = false;
        for _ in 0..MOST_SEARCHES {
            is_asked =
                is_asked || is_asked_behind_a_false_door().map_err(fail)?;
        }

        prop_assert!(is_asked);
    }
}
