use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};

use orchestration_core::device::RunnerLink;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::NetworkReach;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::distant_pair::{
    has_mail, link_from_elsewhere, on_another_network, start_talking,
    tell_both_ways,
};
use crate::own_machine::inside_own_machine;
use crate::reach_choice_properties::any_reach;
use crate::town::{Machine, any_own_ip, build_runtime, open_pair, pair};

const REACH_CASES: u32 = 8;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REACH_CASES))]

    #[test]
    fn test_connect_property_a_closed_place_elsewhere_gets_nothing(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        reach in any_reach(),
    ) {
        let trap = UdpSocket::bind((ip.to_canonical(), 0))?;
        let trap_place = trap.local_addr()?;

        let dialed = build_runtime()?.block_on(async {
            let elsewhere = on_another_network(reach);
            let laptop = Machine::open_among(&laptop_secret, ip, elsewhere)?;
            let mut home = Machine::open(&home_secret, ip)?.address;
            home.direct_addresses = vec![trap_place];
            laptop.endpoint.know_only(&[home.clone()])?;
            laptop.dial_in_vain(&home).await
        });

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
        prop_assert!(!has_mail(&trap)?);
    }

    #[test]
    fn test_own_places_property_lead_to_this_very_front_door(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let link_kind = build_runtime()?.block_on(async {
            let ip = IpAddr::from(Ipv4Addr::LOCALHOST);
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            let mut address = home.address.clone();
            address.direct_addresses = home.front_door.own_places();
            let link = laptop.dial(&address).await?;
            Ok::<_, PeerError>(link.link_kind())
        })?;

        prop_assert_eq!(link_kind, RunnerLink::LocalNetwork);
    }

    #[test]
    fn test_connect_property_only_the_shared_network_is_used(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        reach in any_reach(),
    ) {
        let trap = UdpSocket::bind((Ipv6Addr::LOCALHOST, 0))?;
        let trap_place = trap.local_addr()?;

        let link_kind = build_runtime()?.block_on(async {
            let ip = IpAddr::from(Ipv4Addr::LOCALHOST);
            let mut older_only = inside_own_machine();
            older_only.networks.retain(|network| network.own_ip.is_ipv4());
            older_only.reach = reach;
            let laptop = Machine::open_among(&laptop_secret, ip, older_only)?;
            let home = Machine::open(&home_secret, ip)?;
            pair(&laptop, &home)?;
            let mut address = home.address.clone();
            address.direct_addresses.insert(0, trap_place);
            let link = laptop.dial(&address).await?;
            Ok::<_, PeerError>(link.link_kind())
        })?;

        prop_assert_eq!(link_kind, RunnerLink::LocalNetwork);
        prop_assert!(!has_mail(&trap)?);
    }

    #[test]
    fn test_open_property_a_device_kept_at_home_answers_no_other_network(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let dialed = build_runtime()?.block_on(async {
            let kept = on_another_network(NetworkReach::SameNetworkOnly);
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open_among(&home_secret, ip, kept)?;
            pair(&laptop, &home)?;
            laptop.dial_in_vain(&home.address).await
        });

        prop_assert!(matches!(dialed, Err(PeerError::Unreachable)));
    }

    #[test]
    fn test_link_kind_property_each_side_names_its_own_view(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (near, far, closed) = build_runtime()?.block_on(async {
            let linked =
                link_from_elsewhere(&laptop_secret, &home_secret, ip).await?;
            let near = linked.link.link_kind();
            let _talk = start_talking(&linked.link, &linked.guest).await?;
            let far = linked.guest.link_kind();
            linked.link.cut_off();
            Ok::<_, PeerError>((near, far, linked.link.link_kind()))
        })?;

        prop_assert_eq!(near, RunnerLink::LocalNetwork);
        prop_assert_eq!(far, RunnerLink::Direct);
        prop_assert_eq!(closed, RunnerLink::Unreachable);
    }

    #[test]
    fn test_set_reach_property_switching_off_ends_links_elsewhere_at_once(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        comes_home_first in any::<bool>(),
    ) {
        let told = build_runtime()?.block_on(async {
            let linked =
                link_from_elsewhere(&laptop_secret, &home_secret, ip).await?;
            let mut talk = start_talking(&linked.link, &linked.guest).await?;
            let before = tell_both_ways(&mut talk).await;
            let front_door = &linked.home.front_door;
            if comes_home_first {
                let own_networks = inside_own_machine().networks;
                let _has_moved = front_door.set_networks(own_networks);
            }
            front_door.set_reach(NetworkReach::SameNetworkOnly);
            let after = tell_both_ways(&mut talk).await;
            Ok::<_, PeerError>([before, after])
        })?;

        prop_assert_eq!(told, [[true; 2], [comes_home_first; 2]]);
    }
}
