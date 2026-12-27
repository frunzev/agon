use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::slice::from_ref;
use std::sync::Arc;

use orchestration_p2p::doorkeeper::Arrival;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::network::Network;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::hand_made_device::{
    HandMadeDevice, collect_reply, open_street, receive_mail,
};
use crate::own_machine::inside_own_machine;
use crate::town::{Machine, TOWN_PROTOCOL, any_own_ip, build_runtime};

const MORE_THAN_UNNAMED_PLACES_GET: usize = 4;
const MOVING_CASES: u32 = 24;
const ONE_ADDRESS: u8 = 32;
const ELSEWHERE: IpAddr =
    IpAddr::V6(Ipv6Addr::new(0x2001, 0x470, 0, 0, 0, 0, 0, 1));

async fn list_places_that_count_as_named(
    caller_secret: &EndpointSecret,
    listener: &Machine,
    own_ips: &[IpAddr],
) -> Result<Vec<IpAddr>, PeerError> {
    let true_place = listener.place();
    let mut caller =
        HandMadeDevice::open(caller_secret, true_place.ip()).await?;
    caller.doorkeeper.remember(&listener.address)?;
    listener.endpoint.know_only(from_ref(&caller.address))?;
    let greeting = caller.write_greeting(&listener.address, true_place)?;
    let question =
        collect_reply(&caller.street, &greeting, true_place).await?;

    let mut named_ips = Vec::new();
    for own_ip in own_ips {
        let place = SocketAddr::new(*own_ip, true_place.port());
        if let Arrival::Replies(_) = caller.hear(&question, place)? {
            named_ips.push(*own_ip);
        }
    }
    Ok(named_ips)
}

async fn collect_answers(
    caller: &mut HandMadeDevice,
    listener: &Machine,
) -> Result<Vec<(SocketAddr, Vec<u8>)>, PeerError> {
    caller.doorkeeper.remember(&listener.address)?;
    listener.endpoint.know_only(from_ref(&caller.address))?;
    let stranger_street = open_street(listener.place().ip()).await?;
    let stranger_place =
        stranger_street.local_addr().map_err(PeerError::Socket)?;
    let own_place = caller.address.direct_addresses[0];
    caller.doorkeeper.stand_at(vec![own_place, stranger_place]);

    let true_place = listener.place();
    let own_street = Arc::clone(&caller.street);
    let roads = [
        (true_place, own_street.as_ref()),
        (stranger_place, &stranger_street),
    ];
    let mut questions = Vec::new();
    for (called_place, street) in roads {
        let greeting =
            caller.write_greeting(&listener.address, called_place)?;
        let question = collect_reply(street, &greeting, true_place).await?;
        questions.push(question);
    }

    let mut answers = Vec::new();
    for ((called_place, street), question) in roads.iter().zip(&questions) {
        let proof = caller.write_proof(question, *called_place)?;
        let answer = collect_reply(street, &proof, true_place).await?;
        answers.push((*called_place, answer));
    }
    Ok(answers)
}

fn count_accepted_answers(
    caller: &mut HandMadeDevice,
    answers: &[(SocketAddr, Vec<u8>)],
) -> Result<usize, PeerError> {
    let mut answer_count = 0;
    for (from, answer) in answers {
        let arrival = caller.hear(answer, *from)?;
        let is_answer = matches!(arrival, Arrival::Reached { .. });
        answer_count += usize::from(is_answer);
    }
    Ok(answer_count)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: MOVING_CASES,
        max_shrink_iters: MOVING_CASES,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_set_networks_property_a_waiting_device_names_its_new_places(
        caller_secret in any_secret(),
        listener_secret in any_secret(),
        ip in any_own_ip(),
        endings in prop::collection::btree_set(
            any::<u8>(),
            MORE_THAN_UNNAMED_PLACES_GET..8,
        ),
        is_open_before_moving in any::<bool>(),
    ) {
        prop_assume!(caller_secret != listener_secret);
        let mut moved = inside_own_machine();
        let mut own_ips = Vec::new();
        for ending in endings {
            let own_ip = IpAddr::from(Ipv4Addr::new(10, 0, 0, ending));
            own_ips.push(own_ip);
            moved.networks.push(Network {
                own_ip,
                prefix_length: ONE_ADDRESS,
            });
        }

        let named_ips = build_runtime()?.block_on(async {
            let listener = if is_open_before_moving {
                let listener = Machine::open(&listener_secret, ip)?;
                let _has_moved =
                    listener.front_door.set_networks(moved.networks);
                listener
            } else {
                Machine::open_among(&listener_secret, ip, moved)?
            };
            list_places_that_count_as_named(
                &caller_secret,
                &listener,
                &own_ips,
            )
            .await
        })?;

        prop_assert_eq!(named_ips, own_ips);
    }
}

proptest! {
    #[test]
    fn test_connect_property_a_calling_device_names_its_true_place(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
        copy_ports in prop::collection::btree_set(1_u16.., 3..10),
        other_network_count in 0_u8..40,
    ) {
        prop_assume!(laptop_secret != home_secret);
        let mut surroundings = inside_own_machine();
        for number in 0..other_network_count {
            surroundings.networks.push(Network {
                own_ip: Ipv4Addr::new(10, 0, 0, number).into(),
                prefix_length: ONE_ADDRESS,
            });
        }
        let replied_places = build_runtime()?.block_on(async {
            let laptop =
                Machine::open_among(&laptop_secret, ip, surroundings)?;
            let own_ip = laptop.place().ip();
            let mut home = HandMadeDevice::open(&home_secret, own_ip).await?;
            home.doorkeeper.remember(&laptop.address)?;
            laptop.endpoint.know_only(from_ref(&home.address))?;
            let calling = laptop.endpoint.clone();
            let home_address = home.address.clone();
            tokio::spawn(async move {
                calling.connect(&home_address, TOWN_PROTOCOL).await
            });

            let (greeting, from) = receive_mail(&home.street).await?;
            for port in copy_ports {
                home.hear(&greeting, SocketAddr::new(ELSEWHERE, port))?;
            }
            let mut replied_places = Vec::new();
            if let Arrival::Replies(letters) = home.hear(&greeting, from)? {
                for letter in letters {
                    replied_places.push(letter.route.remote);
                }
            }
            Ok::<_, PeerError>((replied_places, laptop.place()))
        })?;

        let (replied_places, laptop_place) = replied_places;
        prop_assert_eq!(replied_places, [laptop_place]);
    }

    #[test]
    fn test_accept_property_an_answer_names_the_place_that_was_called(
        caller_secret in any_secret(),
        listener_secret in any_secret(),
        ip in any_own_ip(),
        is_true_place_first in any::<bool>(),
    ) {
        prop_assume!(caller_secret != listener_secret);
        let answer_count = build_runtime()?.block_on(async {
            let listener = Machine::open(&listener_secret, ip)?;
            let own_ip = listener.place().ip();
            let mut caller =
                HandMadeDevice::open(&caller_secret, own_ip).await?;
            let mut answers = collect_answers(&mut caller, &listener).await?;
            if !is_true_place_first {
                answers.reverse();
            }
            count_accepted_answers(&mut caller, &answers)
        })?;

        let expected_count = if is_true_place_first { 1 } else { 2 };
        prop_assert_eq!(answer_count, expected_count);
    }
}
