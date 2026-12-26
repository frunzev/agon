use std::thread;
use std::time::Duration;

use proptest::prelude::*;

use crate::local_network_properties::announcing::Announcer;
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::local_network_properties::new_device_search::check_new_device_asks_at_most_once;
use crate::local_network_properties::search_joining::{
    create_fresh_code, join_once, search_cases,
};
use crate::support::test_device::{TestDevice, fail};

const LATE_ANSWER_WAIT: Duration = Duration::from_secs(8);

fn announce_plainly(
    server: &CountingPeerServer,
) -> Result<Announcer, TestCaseError> {
    let port = server.ipv4_port().map_err(fail)?;
    let mut announcer = Announcer::start().map_err(fail)?;
    announcer
        .announce_server_address(&server.announced_address(), port)
        .map_err(fail)?;
    Ok(announcer)
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_local_network_search_start_property_sees_earlier_servers(
        _round in 0_u8..1,
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let _announcer = announce_plainly(&server)?;

        check_new_device_asks_at_most_once(&[&server])?;
    }

    #[test]
    fn test_local_network_search_drop_property_a_late_server_is_never_asked(
        _round in 0_u8..1,
    ) {
        let joining = TestDevice::start().map_err(fail)?;
        let code = create_fresh_code();
        join_once(&joining, &code).map_err(fail)?;
        let server = CountingPeerServer::start().map_err(fail)?;

        let _announcer = announce_plainly(&server)?;
        thread::sleep(LATE_ANSWER_WAIT);

        prop_assert_eq!(server.count_connections_with_code(&code), 0);
    }
}
