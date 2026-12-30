use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use agon_modules::devices::{
    NO_COURIER, PairingCode, PeerAddress, ServerAddress,
};
use proptest::prelude::*;
use proptest::test_runner::Config;

use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::support::error_description::describe;
use crate::support::hosting_steps::{
    NO_SERVER_ACCEPTED_CODE, NO_SERVER_ON_NETWORK,
};
use crate::support::pairing_steps::join_on_local_network;
use crate::support::test_device::TestDevice;

const SEARCH_CASES: u32 = 1;
const ASKING_LIMIT: Duration = Duration::from_secs(240);
const LOOPBACK_ADDRESSES: [Ipv4Addr; 3] = [
    Ipv4Addr::LOCALHOST,
    Ipv4Addr::new(127, 0, 0, 2),
    Ipv4Addr::new(127, 0, 0, 3),
];
const NEVER_ASKED: &str = "no search asked the announced server";

pub fn search_cases() -> Config {
    Config {
        cases: SEARCH_CASES,
        max_shrink_iters: 0,
        ..Config::default()
    }
}

pub fn create_fresh_code() -> Result<String, String> {
    let code = PairingCode::generate().map_err(describe)?;
    Ok(code.display())
}

pub fn loopback_direct_addresses(port: u16) -> Vec<SocketAddr> {
    let mut direct_addresses = Vec::new();
    for loopback in LOOPBACK_ADDRESSES {
        direct_addresses.push(SocketAddr::from((loopback, port)));
    }
    direct_addresses
}

pub fn describe_with_direct_addresses(
    server: &CountingPeerServer,
    direct_addresses: &[SocketAddr],
) -> String {
    let address = ServerAddress::Peer(PeerAddress {
        direct_addresses: direct_addresses.to_vec(),
        courier_public_key: NO_COURIER,
        ..server.peer_address()
    });
    address.to_string()
}

pub fn join_once(joining: &TestDevice, code: &str) -> Result<(), String> {
    let joined = join_on_local_network(joining, code);
    match joined {
        Err(problem)
            if problem == NO_SERVER_ACCEPTED_CODE
                || problem == NO_SERVER_ON_NETWORK =>
        {
            Ok(())
        }
        unexpected => Err(format!("the join ended as {unexpected:?}")),
    }
}

pub fn count_asks_until_asked(
    joining: &TestDevice,
    servers: &[&CountingPeerServer],
    skipped: &[&CountingPeerServer],
) -> Result<Vec<Vec<usize>>, String> {
    let mut counts_per_search = Vec::new();
    let mut is_asked = vec![false; servers.len()];
    let started = Instant::now();
    while started.elapsed() < ASKING_LIMIT {
        let code = create_fresh_code()?;
        for server in servers.iter().chain(skipped) {
            server.expect_visitor(&code)?;
        }
        join_once(joining, &code)?;
        let mut counts = Vec::new();
        for (position, server) in servers.iter().enumerate() {
            let count = server.count_connections_with_code(&code);
            is_asked[position] = is_asked[position] || count > 0;
            counts.push(count);
        }
        counts_per_search.push(counts);
        if is_asked.iter().all(|asked| *asked) {
            return Ok(counts_per_search);
        }
    }
    Err(format!("{NEVER_ASKED}: {counts_per_search:?}"))
}

pub fn check_asked_at_most_once(
    counts_per_search: &[Vec<usize>],
) -> Result<(), TestCaseError> {
    for counts in counts_per_search {
        for count in counts {
            prop_assert!(*count <= 1, "{:?}", counts_per_search);
        }
    }
    Ok(())
}
