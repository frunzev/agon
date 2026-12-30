use std::thread;
use std::time::Duration;

use proptest::prelude::*;

use crate::device::local_network_properties::announcing::Announcer;
use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::device::local_network_properties::search_joining::{
    check_asked_at_most_once, count_asks_until_asked, search_cases,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const LATE_ANNOUNCEMENT_PAUSE: Duration = Duration::from_secs(2);

pub fn announce_into(
    announcer: &mut Announcer,
    server: &CountingPeerServer,
) -> Result<(), String> {
    let port = server.port();
    announcer.announce_server_address(&server.announced_address(), port)
}

pub fn announce_later(
    server: &CountingPeerServer,
) -> Result<Announcer, String> {
    thread::sleep(LATE_ANNOUNCEMENT_PAUSE);
    let mut announcer = Announcer::start()?;
    announce_into(&mut announcer, server)?;
    Ok(announcer)
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_next_server_address_property_offers_a_server_announced_late(
        _round in 0_u8..1,
    ) {
        let early = CountingPeerServer::start().map_err(fail)?;
        let late = CountingPeerServer::start().map_err(fail)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        announce_into(&mut announcer, &early).map_err(fail)?;
        let joining = TestDevice::start().map_err(fail)?;

        let (counts, late_announcer) = thread::scope(|scope| {
            let announcing = scope.spawn(|| announce_later(&late));
            let servers = [&early, &late];
            let counts = count_asks_until_asked(&joining, &servers, &[]);
            (counts, announcing.join())
        });

        let is_announced = matches!(late_announcer, Ok(Ok(_)));
        prop_assert!(is_announced, "the late announcement failed");
        check_asked_at_most_once(&counts.map_err(fail)?)?;
    }
}
