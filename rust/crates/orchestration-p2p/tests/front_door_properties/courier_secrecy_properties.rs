use std::slice::from_ref;
use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::Surroundings;
use proptest::prelude::*;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::false_courier::{
    FalseCourier, Trick, call_at, call_courier, open_iroh, read_courier_key,
    wait_for_direct_place,
};
use crate::linked_pair::on_another_network;
use crate::own_machine::inside_own_machine;
use crate::relay_post::RelayPost;
use crate::town::{Machine, TOWN_PROTOCOL, build_runtime, hear_echo, pair};

const SECRECY_CASES: u32 = 4;
const SHORTEST_MESSAGE: usize = 16;
const LONGEST_MESSAGE: usize = 4_000;
const TALKING_TIME: Duration = Duration::from_secs(10);
const DECEIVED_TIME: Duration = Duration::from_secs(2);

struct WatchedPair {
    laptop: Machine,
    home: Machine,
    far_home: PeerAddress,
    false_courier: FalseCourier,
    _post: RelayPost,
}

impl WatchedPair {
    async fn open(
        [laptop_secret, home_secret, thief_secret]: &[EndpointSecret; 3],
        laptop_surroundings: Surroundings,
    ) -> Result<Self, PeerError> {
        let post = RelayPost::open().await?;
        let laptop = post.open_machine(laptop_secret, laptop_surroundings)?;
        let home = post.open_machine(home_secret, inside_own_machine())?;
        let victims = [&laptop.address, &home.address];
        let false_courier =
            FalseCourier::start(**thief_secret, &post.relays, victims).await?;
        let far_laptop = false_courier.pose_as_courier_of(&laptop.address);
        let far_home = false_courier.pose_as_courier_of(&home.address);
        laptop.endpoint.know_only(from_ref(&far_home))?;
        home.endpoint.know_only(from_ref(&far_laptop))?;
        home.start_echoing();
        Ok(Self {
            laptop,
            home,
            far_home,
            false_courier,
            _post: post,
        })
    }

    async fn link(&self) -> Result<PeerConnection, PeerError> {
        self.laptop.dial(&self.far_home).await
    }

    fn list_secrets(&self, message: &[u8]) -> Vec<Vec<u8>> {
        let mut secrets = vec![message.to_vec(), TOWN_PROTOCOL.to_vec()];
        for address in [&self.laptop.address, &self.home.address] {
            secrets.push(address.endpoint_public_key.to_vec());
            secrets.push(address.door_public_key.to_vec());
            secrets.push(address.courier_public_key.to_vec());
        }
        secrets
    }
}

fn any_three_secrets() -> impl Strategy<Value = [EndpointSecret; 3]> {
    [any_secret(), any_secret(), any_secret()].prop_filter(
        "every device has a secret of its own",
        |[first, second, third]| {
            first != second && second != third && third != first
        },
    )
}

fn any_message() -> impl Strategy<Value = Vec<u8>> {
    prop::collection::vec(any::<u8>(), SHORTEST_MESSAGE..LONGEST_MESSAGE)
}

fn is_inside(letter: &[u8], secret: &[u8]) -> bool {
    letter.windows(secret.len()).any(|part| part == secret)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SECRECY_CASES))]

    #[test]
    fn test_courier_property_a_hostile_iroh_reads_nothing(
        secrets in any_three_secrets(),
        message in any_message(),
    ) {
        let (echo, letters, hidden) = build_runtime()?.block_on(async {
            let elsewhere = on_another_network();
            let watched = WatchedPair::open(&secrets, elsewhere).await?;
            let link = watched.link().await?;
            let echo = hear_echo(&link, &message).await?;
            let letters = watched.false_courier.notebook().letters.clone();
            Ok::<_, PeerError>((echo, letters, watched.list_secrets(&message)))
        })?;

        prop_assert!(echo == message, "the message changed on the way");
        prop_assert!(!letters.is_empty());
        for letter in &letters {
            for secret in &hidden {
                prop_assert!(!is_inside(letter, secret), "{secret:02x?}");
            }
            for part in message.as_chunks::<SHORTEST_MESSAGE>().0 {
                prop_assert!(!is_inside(letter, part), "{part:02x?}");
            }
        }
    }

    #[test]
    fn test_courier_property_a_hostile_iroh_changes_no_word(
        secrets in any_three_secrets(),
        message in any_message(),
        position in any::<usize>(),
        difference in 1..=u8::MAX,
    ) {
        let (honest_echo, false_echo) = build_runtime()?.block_on(async {
            let elsewhere = on_another_network();
            let watched = WatchedPair::open(&secrets, elsewhere).await?;
            let link = watched.link().await?;
            let honest_echo = hear_echo(&link, &message).await?;

            let trick = Trick::Change { position, difference };
            watched.false_courier.notebook().trick = trick;
            let talk = hear_echo(&link, &message);
            let false_echo = timeout(DECEIVED_TIME, talk).await;
            Ok::<_, PeerError>((honest_echo, false_echo))
        })?;

        prop_assert!(honest_echo == message);
        prop_assert!(!matches!(false_echo, Ok(Ok(_))));
    }

    #[test]
    fn test_courier_property_a_repeated_letter_changes_nothing(
        secrets in any_three_secrets(),
        message in any_message(),
        copy_count in 1_usize..4,
    ) {
        let echo = build_runtime()?.block_on(async {
            let elsewhere = on_another_network();
            let watched = WatchedPair::open(&secrets, elsewhere).await?;
            let trick = Trick::Repeat { copy_count };
            watched.false_courier.notebook().trick = trick;
            let link = watched.link().await?;
            timeout(TALKING_TIME, hear_echo(&link, &message))
                .await
                .map_err(|_| PeerError::Unreachable)?
        })?;

        prop_assert!(echo == message, "the message changed on the way");
    }

    #[test]
    fn test_courier_property_one_network_hands_iroh_nothing(
        secrets in any_three_secrets(),
        message in any_message(),
    ) {
        let (echo, link_kind, caller_count) =
            build_runtime()?.block_on(async {
                let nearby = inside_own_machine();
                let watched = WatchedPair::open(&secrets, nearby).await?;
                let link = watched.link().await?;
                let echo = hear_echo(&link, &message).await?;
                let notebook = watched.false_courier.notebook();
                let caller_count = notebook.caller_count;
                Ok::<_, PeerError>((echo, link.link_kind(), caller_count))
            })?;

        prop_assert!(echo == message, "the message changed on the way");
        prop_assert_eq!(link_kind, RunnerLink::LocalNetwork);
        prop_assert_eq!(caller_count, 0);
    }

    #[test]
    fn test_courier_property_a_stranger_gets_no_answer(
        [laptop_secret, home_secret, stranger_secret] in any_three_secrets(),
    ) {
        let (is_friend_answered, is_stranger_answered) =
            build_runtime()?.block_on(async {
                let post = RelayPost::open().await?;
                let elsewhere = on_another_network();
                let laptop = post.open_machine(&laptop_secret, elsewhere)?;
                let nearby = inside_own_machine();
                let home = post.open_machine(&home_secret, nearby)?;
                pair(&laptop, &home)?;
                let friendship = laptop.dial(&home.address).await;

                let stranger =
                    open_iroh(*stranger_secret, &post.relays).await?;
                let courier_key = read_courier_key(&home.address)?;
                let calling =
                    call_courier(&stranger, &post.relays, courier_key);
                let called = timeout(DECEIVED_TIME, calling).await;
                Ok::<_, PeerError>((friendship.is_ok(), called.is_ok()))
            })?;

        prop_assert!(is_friend_answered);
        prop_assert!(!is_stranger_answered);
    }

    #[test]
    fn test_courier_property_a_stranger_at_the_direct_place_gets_no_answer(
        [friend_secret, home_secret, stranger_secret] in any_three_secrets(),
    ) {
        let is_answered = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let friend = open_iroh(*friend_secret, &post.relays).await?;
            let nearby = inside_own_machine();
            let home = post.open_machine(&home_secret, nearby)?;
            let friend_address = PeerAddress {
                courier_public_key: *friend.id().as_bytes(),
                ..EndpointKeys::from_secret(&friend_secret)
                    .address_at(Vec::new())
            };
            home.endpoint.know_only(&[friend_address])?;
            let home_key = read_courier_key(&home.address)?;
            let ride = call_courier(&friend, &post.relays, home_key).await?;
            let looking = wait_for_direct_place(&ride);
            let direct_place = timeout(TALKING_TIME, looking)
                .await
                .map_err(|_| PeerError::Unreachable)?;

            let stranger = open_iroh(*stranger_secret, &post.relays).await?;
            let calling = call_at(&stranger, home_key, [direct_place]);
            let called = timeout(DECEIVED_TIME, calling).await;
            Ok::<_, PeerError>(called.is_ok())
        })?;

        prop_assert!(!is_answered);
    }
}
