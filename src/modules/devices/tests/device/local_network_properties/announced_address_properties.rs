use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpListener};

use agon_modules::devices::{ServerAddress, generate_server_tag};
use proptest::prelude::*;

use crate::device::local_network_properties::announcing::{
    AnnouncedProperty, Announcer, SERVER_TAG_PROPERTY, take_silent_port,
};
use crate::device::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::device::local_network_properties::search_joining::{
    check_asked_at_most_once, count_asks_until_asked,
    describe_with_direct_addresses, search_cases,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const OTHER_PROPERTY: &str = "address";
const UNREACHABLE_LOOPBACK: Ipv4Addr = Ipv4Addr::new(127, 0, 0, 2);
const ANY_FREE_PORT: u16 = 0;
const WEB_ORIGINS: [&str; 3] =
    ["http://127.0.0.1", "http://localhost", "https://localhost"];

fn hostile_address_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        "[\\PC]{0,40}",
        "peer://[0-9a-f]{0,70}(\\?[a-z]{1,8}=[^&]{0,12})?",
        "(http|https|ftp|file|peer):/{0,3}[^ ]{0,30}",
    ]
    .prop_filter("the text is no server address", |text| {
        ServerAddress::parse(text).is_err()
    })
}

fn check_companion_asked_alone(
    companion: &CountingPeerServer,
    skipped: &[&CountingPeerServer],
) -> Result<(), TestCaseError> {
    let joining = TestDevice::start().map_err(fail)?;

    let counts = count_asks_until_asked(&joining, &[companion], skipped)
        .map_err(fail)?;

    check_asked_at_most_once(&counts)?;
    for server in skipped {
        prop_assert_eq!(server.count_connections(), 0);
    }
    Ok(())
}

fn announce_companion(
    announcer: &mut Announcer,
    companion: &CountingPeerServer,
) -> Result<(), TestCaseError> {
    let port = companion.port();
    let companion_address = companion.announced_address();
    announcer
        .announce_server_address(&companion_address, port)
        .map_err(fail)
}

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_read_announced_address_property_no_address_property_is_skipped(
        _round in 0_u8..1,
    ) {
        let skipped = CountingPeerServer::start().map_err(fail)?;
        let companion = CountingPeerServer::start().map_err(fail)?;
        let skipped_port = skipped.port();
        let skipped_address = skipped.announced_address();
        let tag =
            generate_server_tag(&skipped.peer_address()).map_err(fail)?;
        let properties: [AnnouncedProperty<'_>; 2] = [
            (OTHER_PROPERTY, skipped_address.as_str()),
            (SERVER_TAG_PROPERTY, tag.as_str()),
        ];
        let mut announcer = Announcer::start().map_err(fail)?;
        announcer.announce(&properties, skipped_port).map_err(fail)?;
        announce_companion(&mut announcer, &companion)?;

        check_companion_asked_alone(&companion, &[&skipped])?;
    }

    #[test]
    fn test_read_announced_address_property_a_hostile_address_is_skipped(
        hostile_address in hostile_address_strategy(),
    ) {
        let companion = CountingPeerServer::start().map_err(fail)?;
        let silent_port = take_silent_port().map_err(fail)?;
        let port = silent_port.local_addr().map_err(fail)?.port();
        let mut announcer = Announcer::start().map_err(fail)?;
        announcer
            .announce_server_address(&hostile_address, port)
            .map_err(fail)?;
        announce_companion(&mut announcer, &companion)?;

        check_companion_asked_alone(&companion, &[])?;
    }

    #[test]
    fn test_read_announced_address_property_no_web_address_hears_the_code(
        path in "(/[a-z]{1,8})?",
    ) {
        let stranger = TcpListener::bind((Ipv4Addr::LOCALHOST, ANY_FREE_PORT))
            .map_err(fail)?;
        let port = stranger.local_addr().map_err(fail)?.port();
        let companion = CountingPeerServer::start().map_err(fail)?;
        let mut announcer = Announcer::start().map_err(fail)?;
        for origin in WEB_ORIGINS {
            let web_address = format!("{origin}:{port}{path}");
            announcer
                .announce_server_address(&web_address, port)
                .map_err(fail)?;
        }
        announce_companion(&mut announcer, &companion)?;

        check_companion_asked_alone(&companion, &[])?;

        stranger.set_nonblocking(true).map_err(fail)?;
        let heard = stranger.accept().map_err(|problem| problem.kind());
        prop_assert_eq!(heard.err(), Some(ErrorKind::WouldBlock));
    }

    #[test]
    fn test_read_announced_address_property_uses_the_service_port(
        _round in 0_u8..1,
    ) {
        let misplaced = CountingPeerServer::start().map_err(fail)?;
        let companion = CountingPeerServer::start().map_err(fail)?;
        let silent_port = take_silent_port().map_err(fail)?;
        let wrong_port = silent_port.local_addr().map_err(fail)?.port();
        let misplaced_address = misplaced.announced_address();
        let mut announcer = Announcer::start().map_err(fail)?;
        announcer
            .announce_server_address(&misplaced_address, wrong_port)
            .map_err(fail)?;
        announce_companion(&mut announcer, &companion)?;

        check_companion_asked_alone(&companion, &[&misplaced])?;
    }

    #[test]
    fn test_read_announced_address_property_adds_the_resolved_address(
        _round in 0_u8..1,
    ) {
        let server = CountingPeerServer::start().map_err(fail)?;
        let port = server.port();
        let unreachable = SocketAddr::from((UNREACHABLE_LOOPBACK, port));
        let announced =
            describe_with_direct_addresses(&server, &[unreachable]);
        let mut announcer = Announcer::start().map_err(fail)?;
        announcer
            .announce_server_address(&announced, port)
            .map_err(fail)?;

        check_companion_asked_alone(&server, &[])?;
    }
}
