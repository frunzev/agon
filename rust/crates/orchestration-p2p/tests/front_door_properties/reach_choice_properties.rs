use std::net::{IpAddr, Ipv4Addr};

use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use proptest::prelude::*;

use crate::own_machine::inside_own_machine;
use crate::town::{any_own_ip, build_runtime};

const CHOICE_CASES: u32 = 32;
const MOST_CHOICES: usize = 6;
const NETWORK_LENGTH: u8 = 24;

pub fn any_reach() -> impl Strategy<Value = NetworkReach> {
    prop_oneof![
        Just(NetworkReach::SameNetworkOnly),
        Just(NetworkReach::AnyNetwork),
    ]
}

fn open_with(ip: IpAddr, reach: NetworkReach) -> Result<FrontDoor, PeerError> {
    let surroundings = Surroundings {
        reach,
        ..inside_own_machine()
    };
    FrontDoor::open(ip, &[], surroundings)
}

fn network_around(octets: [u8; 4]) -> Network {
    Network {
        own_ip: IpAddr::from(octets),
        prefix_length: NETWORK_LENGTH,
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHOICE_CASES))]

    #[test]
    fn test_reach_property_names_the_latest_choice(
        ip in any_own_ip(),
        first_reach in any_reach(),
        later_reaches in prop::collection::vec(any_reach(), 0..MOST_CHOICES),
    ) {
        let runtime = build_runtime()?;
        let _entered = runtime.enter();
        let front_door = open_with(ip, first_reach)?;
        let mut named_reaches = vec![front_door.reach()];
        for reach in &later_reaches {
            front_door.set_reach(*reach);
            named_reaches.push(front_door.reach());
        }

        let chosen_reaches = [vec![first_reach], later_reaches].concat();
        prop_assert_eq!(named_reaches, chosen_reaches);
    }

    #[test]
    fn test_allows_property_the_whole_internet_only_when_chosen(
        ip in any_own_ip(),
        reach in any_reach(),
        other_ip in any::<IpAddr>(),
    ) {
        let runtime = build_runtime()?;
        let _entered = runtime.enter();
        let front_door = open_with(ip, NetworkReach::AnyNetwork)?;
        front_door.set_reach(reach);

        let is_own = other_ip.to_canonical().is_loopback();
        let is_expected = is_own || reach == NetworkReach::AnyNetwork;
        prop_assert_eq!(front_door.allows(other_ip), is_expected);
        prop_assert!(front_door.allows(IpAddr::from(Ipv4Addr::LOCALHOST)));
    }

    #[test]
    fn test_shares_network_with_property_no_choice_brings_others_near(
        ip in any_own_ip(),
        other_ip in any::<IpAddr>(),
    ) {
        let runtime = build_runtime()?;
        let _entered = runtime.enter();
        let front_door = open_with(ip, NetworkReach::SameNetworkOnly)?;
        let own_ip = IpAddr::from(Ipv4Addr::LOCALHOST);
        let is_own = other_ip.to_canonical().is_loopback();

        for reach in
            [NetworkReach::SameNetworkOnly, NetworkReach::AnyNetwork]
        {
            front_door.set_reach(reach);
            prop_assert_eq!(front_door.shares_network_with(other_ip), is_own);
            prop_assert!(front_door.shares_network_with(own_ip));
        }
    }

    #[test]
    fn test_allows_property_follows_the_device_to_its_new_network(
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
        let front_door = open_with(ip, NetworkReach::SameNetworkOnly)?;
        let neighbor = IpAddr::from([first, second, third, other_number]);
        let was_allowed = front_door.allows(neighbor);

        let has_moved = front_door.set_networks(vec![
            network_around(own_octets),
        ]);

        prop_assert!(has_moved);
        prop_assert!(!was_allowed);
        prop_assert!(front_door.allows(neighbor));
        prop_assert!(!front_door.allows(IpAddr::from(other_octets)));
    }
}
