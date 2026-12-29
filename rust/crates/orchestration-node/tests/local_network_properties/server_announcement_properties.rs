use orchestration_node::server_address::ServerAddress;
use orchestration_security::server_tag::is_server_tag_of;
use proptest::prelude::*;

use crate::hosting_properties::hosting_desk::{
    heavy_cases, read_hosted_peer_address,
};
use crate::local_network_properties::announcing::{
    LOOPBACK, SERVER_ADDRESS_PROPERTY, SERVER_TAG_PROPERTY,
};
use crate::local_network_properties::server_desk::{ServerDesk, hear_server};
use crate::support::announcement_watching::WatchedAnnouncement;
use crate::support::hosting_steps::HostingDevice;
use crate::support::peer_samples::any_secret;
use crate::support::test_device::fail;

const ANNOUNCEMENT_CASES: u32 = 2;

pub fn watch_hosted_announcement(
    hosting: &HostingDevice,
) -> Result<WatchedAnnouncement, String> {
    hear_server(&read_hosted_peer_address(&hosting.device)?)
}

proptest! {
    #![proptest_config(heavy_cases(ANNOUNCEMENT_CASES))]

    #[test]
    fn test_server_announcement_start_property_only_an_open_code_shows_keys(
        secret in any_secret(),
        has_open_code in any::<bool>(),
    ) {
        let desk = ServerDesk::open(&secret).map_err(fail)?;
        let server = desk.address();
        let _announcement =
            desk.announce(&server, has_open_code).map_err(fail)?;

        let heard = hear_server(&server).map_err(fail)?;

        let [(property, value)] = heard.properties.as_slice() else {
            return Err(fail(format!("{heard:?}")));
        };
        if has_open_code {
            let shown = ServerAddress::parse(value).map_err(fail)?;
            let keys = ServerAddress::Peer(server).without_places();
            prop_assert_eq!(property, SERVER_ADDRESS_PROPERTY);
            prop_assert_eq!(value, &keys.to_string());
            prop_assert_eq!(shown, keys);
        } else {
            prop_assert_eq!(property, SERVER_TAG_PROPERTY);
            prop_assert!(is_server_tag_of(value, &server), "{}", value);
        }
        prop_assert_eq!(heard.port, desk.front_door.place().port());
        prop_assert_eq!(Vec::from_iter(heard.ips), [LOOPBACK]);
    }

    #[test]
    fn test_server_announcement_fmt_property_names_only_the_service(
        secret in any_secret(),
        has_open_code in any::<bool>(),
    ) {
        let desk = ServerDesk::open(&secret).map_err(fail)?;
        let server = desk.address();
        let announcement =
            desk.announce(&server, has_open_code).map_err(fail)?;

        let heard = hear_server(&server).map_err(fail)?;

        let expected = format!(
            "ServerAnnouncement {{ service_name: {:?}, .. }}",
            heard.full_name
        );
        prop_assert_eq!(format!("{announcement:?}"), expected);
    }
}
