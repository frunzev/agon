use agon_modules::devices::generate_server_tag;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::device::local_network_properties::announcing::{
    Announcer, SERVER_TAG_PROPERTY, take_silent_port,
};
use crate::device::local_network_properties::false_announcement_properties::{
    is_reached, locate_server_at, start_server_knowing,
};
use crate::device::local_network_properties::search_joining::search_cases;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;
use crate::support::server_access::use_peer_server;

const HOSTILE_TAG_PATTERN: &str = "[0-9a-f]{0,130}";
const MOST_FALSE_TAGS: usize = 20;

proptest! {
    #![proptest_config(search_cases())]

    #[test]
    fn test_find_moved_peer_property_only_the_own_tag_is_followed(
        caller_secret in any_secret(),
        hostile_tags in vec(HOSTILE_TAG_PATTERN, 0..=MOST_FALSE_TAGS),
        stranger_tag_count in 1..=MOST_FALSE_TAGS,
    ) {
        let server = start_server_knowing(&caller_secret)?;
        let stranger = start_server_knowing(&caller_secret)?;
        let silent_socket = take_silent_port().map_err(fail)?;
        let old_place = silent_socket.local_addr().map_err(fail)?;
        let known_address = locate_server_at(&server, old_place);
        let mut false_tags = hostile_tags;
        for _ in 0..stranger_tag_count {
            let stranger_address = stranger.peer_address();
            let tag = generate_server_tag(&stranger_address).map_err(fail)?;
            false_tags.push(tag);
        }
        let own_tag = generate_server_tag(&known_address).map_err(fail)?;
        let mut network = Announcer::start().map_err(fail)?;
        for false_tag in &false_tags {
            network
                .announce(
                    &[(SERVER_TAG_PROPERTY, false_tag.as_str())],
                    stranger.port(),
                )
                .map_err(fail)?;
        }
        network
            .announce(&[(SERVER_TAG_PROPERTY, own_tag.as_str())], server.port())
            .map_err(fail)?;

        let answer =
            use_peer_server(&caller_secret, &known_address, async |client| {
                Ok(client.check_health().await)
            })
            .map_err(fail)?;

        prop_assert!(is_reached(&answer), "{:?}", answer);
        prop_assert_eq!(server.count_requests(), 1);
        prop_assert_eq!(stranger.count_connections(), 0);
    }
}
