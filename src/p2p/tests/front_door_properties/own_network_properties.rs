use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, UdpSocket};

use orchestration_core::device::RunnerLink;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::linked_pair::{
    has_mail, link_two, on_another_network, start_talking, tell_both_ways,
};
use crate::own_machine::inside_own_machine;
use crate::town::{Machine, any_own_ip, build_runtime, open_pair, pair};

const NETWORK_CASES: u32 = 8;
const NETWORK_LENGTH: u8 = 24;

fn network_around(octets: [u8; 4]) -> Network {
    Network {
        own_ip: IpAddr::from(octets),
        prefix_length: NETWORK_LENGTH,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NETWORK_CASES))]

    #[test]
    fn test_connect_property_a_place_elsewhere_gets_nothing(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let trap = UdpSocket::bind((ip.to_canonical(), 0))?;
        let trap_place = trap.local_addr()?;

        let dialed = build_runtime()?.block_on(async {
            let elsewhere = on_another_network();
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
    ) {
        let trap = UdpSocket::bind((Ipv6Addr::LOCALHOST, 0))?;
        let trap_place = trap.local_addr()?;

        let link_kind = build_runtime()?.block_on(async {
            let ip = IpAddr::from(Ipv4Addr::LOCALHOST);
            let mut older_only = inside_own_machine();
            older_only.networks.retain(|network| network.own_ip.is_ipv4());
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
    fn test_open_property_a_device_answers_no_other_network(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let dialed = build_runtime()?.block_on(async {
            let elsewhere = on_another_network();
            let laptop = Machine::open(&laptop_secret, ip)?;
            let home = Machine::open_among(&home_secret, ip, elsewhere)?;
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
        let (linked_kinds, left_kinds, closed) =
            build_runtime()?.block_on(async {
                let linked =
                    link_two(&laptop_secret, &home_secret, ip).await?;
                let _talk = start_talking(&linked.link, &linked.guest).await?;
                let name_links =
                    || [linked.link.link_kind(), linked.guest.link_kind()];
                let linked_kinds = name_links();
                let elsewhere = on_another_network().networks;
                let _has_moved = linked.home.front_door.set_networks(elsewhere);
                let left_kinds = name_links();
                linked.link.cut_off();
                let closed = linked.link.link_kind();
                Ok::<_, PeerError>((linked_kinds, left_kinds, closed))
            })?;

        prop_assert_eq!(linked_kinds, [RunnerLink::LocalNetwork; 2]);
        prop_assert_eq!(
            left_kinds,
            [RunnerLink::LocalNetwork, RunnerLink::Unreachable],
        );
        prop_assert_eq!(closed, RunnerLink::Unreachable);
    }

    #[test]
    fn test_set_networks_property_only_leaving_a_network_ends_its_links(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        stays in any::<bool>(),
    ) {
        let told = build_runtime()?.block_on(async {
            let linked = link_two(&laptop_secret, &home_secret, ip).await?;
            let mut talk = start_talking(&linked.link, &linked.guest).await?;
            let before = tell_both_ways(&mut talk).await;
            let mut networks = on_another_network().networks;
            if stays {
                networks.extend(inside_own_machine().networks);
            }
            let _has_moved = linked.home.front_door.set_networks(networks);
            let after = tell_both_ways(&mut talk).await;
            Ok::<_, PeerError>([before, after])
        })?;

        prop_assert_eq!(told, [[true; 2], [stays; 2]]);
    }

    #[test]
    fn test_shares_network_with_property_follows_the_device_when_it_moves(
        ip in any_own_ip(),
        [first, second, third] in any::<[u8; 3]>(),
        [own_number, other_number] in any::<[u8; 2]>(),
        other_octets in any::<[u8; 4]>(),
    ) {
        let own_octets = [first, second, third, own_number];
        prop_assume!(other_octets[..3] != own_octets[..3]);
        prop_assume!(!Ipv4Addr::from(own_octets).is_loopback());
        let runtime = build_runtime()?;
        let _entered = runtime.enter();
        let front_door = FrontDoor::open(ip, &[], inside_own_machine())?;
        let neighbor = IpAddr::from([first, second, third, other_number]);
        let was_near = front_door.shares_network_with(neighbor);

        let has_moved = front_door.set_networks(vec![
            network_around(own_octets),
        ]);

        prop_assert!(has_moved);
        prop_assert!(!was_near);
        prop_assert!(front_door.shares_network_with(neighbor));
        let other_ip = IpAddr::from(other_octets);
        prop_assert!(!front_door.shares_network_with(other_ip));
    }
}
