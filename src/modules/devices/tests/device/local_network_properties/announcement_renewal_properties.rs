use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use proptest::prelude::*;

use crate::device::local_network_properties::announcing::LOOPBACK;
use crate::device::local_network_properties::server_desk::{
    ServerDesk, hear_server,
};
use crate::keep_backup::device::hosting_properties::local_announcements::is_announced_by;
use crate::support::announcement_watching::AnnouncementBrowser;
use crate::support::hosting_properties::hosting_desk::heavy_cases;
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const RENEWAL_CASES: u32 = 2;
const SILENCE: Duration = Duration::from_secs(4);

fn any_other_loopback() -> impl Strategy<Value = IpAddr> {
    (2_u8..=254)
        .prop_map(|number| IpAddr::V4(Ipv4Addr::new(127, 0, 0, number)))
}

proptest! {
    #![proptest_config(heavy_cases(RENEWAL_CASES))]

    #[test]
    fn test_server_announcement_renew_property_only_news_bring_new_names(
        secret in any_secret(),
        has_open_code in any::<bool>(),
        is_code_news in any::<bool>(),
        other_ip in any_other_loopback(),
    ) {
        let desk = ServerDesk::open(&secret).map_err(fail)?;
        let server = desk.address();
        let moved_server = desk.address_with(&[LOOPBACK, other_ip]);
        let mut announcement =
            desk.announce(&server, has_open_code).map_err(fail)?;
        let first = hear_server(&server).map_err(fail)?;

        announcement
            .renew(&server, has_open_code, &desk.front_door)
            .map_err(fail)?;
        let unchanged = hear_server(&server).map_err(fail)?;
        let renewal = if is_code_news {
            announcement.renew(&server, !has_open_code, &desk.front_door)
        } else {
            announcement.renew(
                &moved_server,
                has_open_code,
                &desk.front_door,
            )
        };
        renewal.map_err(fail)?;
        let renewed = hear_server(&server).map_err(fail)?;

        prop_assert_eq!(&unchanged.full_name, &first.full_name);
        prop_assert_eq!(&unchanged.host_name, &first.host_name);
        prop_assert_ne!(&renewed.full_name, &first.full_name);
        prop_assert_ne!(&renewed.host_name, &first.host_name);
    }

    #[test]
    fn test_server_announcement_start_property_an_unknown_network_hears_none(
        secret in any_secret(),
        has_open_code in any::<bool>(),
        earlier_ip in any_other_loopback(),
    ) {
        let desk = ServerDesk::open(&secret).map_err(fail)?;
        let earlier_server = desk.address_with(&[earlier_ip]);
        let mut announcement =
            desk.announce(&earlier_server, has_open_code).map_err(fail)?;

        let browser = AnnouncementBrowser::start().map_err(fail)?;
        let heard_early = browser.wait_for_announcement(
            is_announced_by(&earlier_server),
            SILENCE,
        );
        let server = desk.address();
        announcement
            .renew(&server, has_open_code, &desk.front_door)
            .map_err(fail)?;
        let heard = hear_server(&server).map_err(fail)?;

        prop_assert!(heard_early.is_err(), "{:?}", heard_early);
        prop_assert_eq!(Vec::from_iter(heard.ips), [LOOPBACK]);
    }
}
