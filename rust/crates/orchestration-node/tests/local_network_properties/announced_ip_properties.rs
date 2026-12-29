use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};

use mdns_sd::ServiceInfo;
use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_node::local_network::read_announced_address;
use orchestration_node::server_address::ServerAddress;
use proptest::collection::btree_set;
use proptest::prelude::*;

use crate::local_network_properties::announcing::SERVER_ADDRESS_PROPERTY;
use crate::support::peer_samples::any_peer_address;
use crate::support::service_browser::APP_SERVER_SERVICE_TYPE;
use crate::support::test_device::fail;

const INSTANCE_NAME: &str = "app-server";
const HOST_NAME: &str = "app-server.local.";
const MOST_IPS: usize = 6;

proptest! {
    #[test]
    fn test_read_announced_address_property_every_kind_of_ip_is_heard(
        server in any_peer_address(),
        ips in btree_set(any::<IpAddr>(), 1..=MOST_IPS),
        port in 1..=u16::MAX,
    ) {
        let announced = PeerAddress {
            direct_addresses: Vec::new(),
            ..server.clone()
        };
        let announced_text = ServerAddress::Peer(announced).to_string();
        let properties = [(SERVER_ADDRESS_PROPERTY, announced_text.as_str())];
        let announced_ips = Vec::from_iter(ips.iter().copied());
        let service = ServiceInfo::new(
            APP_SERVER_SERVICE_TYPE,
            INSTANCE_NAME,
            HOST_NAME,
            announced_ips.as_slice(),
            port,
            &properties[..],
        );
        let service = service.map_err(fail)?.as_resolved_service();

        let heard = read_announced_address(&service);

        let Some(heard) = heard else {
            return Err(fail("the announcement was not understood"));
        };
        let heard_places = BTreeSet::from_iter(heard.direct_addresses);
        let places = ips.iter().map(|ip| SocketAddr::new(*ip, port));
        prop_assert_eq!(heard_places, BTreeSet::from_iter(places));
        prop_assert_eq!(heard.endpoint_public_key, server.endpoint_public_key);
        prop_assert_eq!(heard.door_public_key, server.door_public_key);
        prop_assert_eq!(heard.courier_public_key, NO_COURIER);
    }
}
