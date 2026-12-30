use std::net::SocketAddr;
use std::slice::from_ref;
use std::time::Duration;

use agon_modules::devices::{
    EndpointSecret, PeerAddress, PeerError, RunnerLink,
};
use proptest::prelude::*;
use tokio::time::sleep;

use crate::link::front_door_properties::courier_properties::any_two_secrets;
use crate::link::front_door_properties::linked_pair::{
    start_talking, tell_both_ways_within,
};
use crate::link::front_door_properties::relay_post::RelayPost;
use crate::link::front_door_properties::roads::{
    BreakableRoad, any_loss, build_deaf_road,
};
use crate::link::front_door_properties::town::{
    Machine, build_runtime, hear_echo,
};
use crate::link::own_machine::inside_own_machine;

const BROKEN_ROAD_CASES: u32 = 6;
const LONGEST_QUIET_MILLISECONDS: u64 = 6_000;
const JUST_HEARD_MILLISECONDS: u64 = 500;
const PATIENCE: Duration = Duration::from_secs(10);
const MESSAGE: &[u8] = b"still talking";

struct Neighbours {
    laptop: Machine,
    home: Machine,
    _post: RelayPost,
}

impl Neighbours {
    async fn open(
        [laptop_secret, home_secret]: &[EndpointSecret; 2],
    ) -> Result<Self, PeerError> {
        let post = RelayPost::open().await?;
        let laptop = post.open_machine(laptop_secret, inside_own_machine())?;
        let home = post.open_machine(home_secret, inside_own_machine())?;
        let placeless_laptop = PeerAddress {
            direct_addresses: Vec::new(),
            ..laptop.address.clone()
        };
        home.endpoint.know_only(from_ref(&placeless_laptop))?;
        Ok(Self {
            laptop,
            home,
            _post: post,
        })
    }

    fn home_behind(
        &self,
        entrance: SocketAddr,
    ) -> Result<PeerAddress, PeerError> {
        let address = PeerAddress {
            direct_addresses: vec![entrance],
            ..self.home.address.clone()
        };
        self.laptop.endpoint.know_only(from_ref(&address))?;
        Ok(address)
    }
}

fn any_quiet_time() -> impl Strategy<Value = u64> {
    prop_oneof![0..JUST_HEARD_MILLISECONDS, 0..LONGEST_QUIET_MILLISECONDS,]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BROKEN_ROAD_CASES))]

    #[test]
    fn test_connect_property_a_road_that_dies_after_the_greeting_is_left(
        secrets in any_two_secrets(),
        loss in any_loss(),
    ) {
        let (echo, link_kind) = build_runtime()?.block_on(async {
            let neighbours = Neighbours::open(&secrets).await?;
            neighbours.home.start_echoing();
            let road = build_deaf_road(neighbours.home.place(), loss)
                .await
                .map_err(PeerError::Socket)?;
            let far_home = neighbours.home_behind(road.entrance)?;

            let link = neighbours.laptop.dial(&far_home).await?;
            let echo = hear_echo(&link, MESSAGE).await?;
            Ok::<_, PeerError>((echo, link.link_kind()))
        })?;

        prop_assert_eq!(echo, MESSAGE);
        prop_assert_eq!(link_kind, RunnerLink::OtherNetwork);
    }

    #[test]
    fn test_admit_property_an_open_link_leaves_a_road_that_dies_silently(
        secrets in any_two_secrets(),
        loss in any_loss(),
        quiet_milliseconds in any_quiet_time(),
    ) {
        let told = build_runtime()?.block_on(async {
            let neighbours = Neighbours::open(&secrets).await?;
            let Neighbours { laptop, home, .. } = &neighbours;
            let road = BreakableRoad::build(home.place())
                .await
                .map_err(PeerError::Socket)?;
            let far_home = neighbours.home_behind(road.entrance)?;
            let (link, guest) = tokio::try_join!(
                laptop.dial(&far_home),
                home.endpoint.accept(),
            )?;
            let mut talk = start_talking(&link, &guest).await?;

            sleep(Duration::from_millis(quiet_milliseconds)).await;
            road.damage.send_replace(Some(loss));
            let told = tell_both_ways_within(PATIENCE, &mut talk).await;
            Ok::<_, PeerError>(told)
        })?;

        prop_assert_eq!(told, [true, true]);
    }
}
