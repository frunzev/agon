use orchestration_node::server_address::ServerAddress;
use proptest::prelude::*;

use super::peer_samples::any_peer_address;

const WEB_PATTERN: &str = "(https://[a-z]{1,12}(\\.[a-z]{2,6})?\
    |http://(127\\.0\\.0\\.1|localhost))(:[1-9][0-9]{1,3})?";

pub fn server_address_strategy() -> impl Strategy<Value = ServerAddress> {
    prop_oneof![
        WEB_PATTERN.prop_filter_map("a web address parses", |text| {
            ServerAddress::parse(&text).ok()
        }),
        any_peer_address().prop_map(ServerAddress::Peer),
    ]
}
