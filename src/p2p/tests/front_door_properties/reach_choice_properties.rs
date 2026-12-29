use std::time::Duration;

use orchestration_core::device::RunnerLink;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::surroundings::{NetworkReach, Surroundings};
use proptest::prelude::*;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::courier_properties::any_two_secrets;
use crate::linked_pair::on_another_network;
use crate::own_machine::{OWN_IP, inside_own_machine};
use crate::relay_post::RelayPost;
use crate::town::{Machine, build_runtime, hear_echo, pair};

const REACH_CASES: u32 = 4;
const CHOICE_CASES: u32 = 32;
const MOST_CHOICES: usize = 6;
const SILENCE: Duration = Duration::from_secs(2);
const PATIENCE: Duration = Duration::from_secs(15);
const MESSAGE: &[u8] = b"only at home";

pub fn any_reach() -> impl Strategy<Value = NetworkReach> {
    prop_oneof![
        Just(NetworkReach::SameNetworkOnly),
        Just(NetworkReach::AnyNetwork),
    ]
}

fn open_two(
    post: &RelayPost,
    [laptop_secret, home_secret]: &[EndpointSecret; 2],
    laptop_surroundings: Surroundings,
) -> Result<[Machine; 2], PeerError> {
    let laptop = post.open_machine(laptop_secret, laptop_surroundings)?;
    let home = post.open_machine(home_secret, inside_own_machine())?;
    Ok([laptop, home])
}

fn choose(machine: &Machine, reach: NetworkReach) {
    machine.front_door.set_reach(reach);
}

async fn passes(link: &PeerConnection) -> bool {
    let heard = timeout(SILENCE, hear_echo(link, MESSAGE)).await;
    matches!(heard, Ok(Ok(echo)) if echo == MESSAGE)
}

async fn dial_until_linked(
    laptop: &Machine,
    home: &Machine,
) -> Result<PeerConnection, PeerError> {
    let dialing = async {
        loop {
            if let Ok(link) = laptop.dial(&home.address).await
                && passes(&link).await
            {
                return link;
            }
        }
    };
    timeout(PATIENCE, dialing)
        .await
        .map_err(|_| PeerError::Unreachable)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REACH_CASES))]

    #[test]
    fn test_set_reach_property_the_relay_never_meets_a_machine_kept_home(
        secrets in any_two_secrets(),
        reaches in [any_reach(), any_reach()],
        is_chosen_first in any::<bool>(),
        is_near in any::<bool>(),
    ) {
        let surroundings = if is_near {
            inside_own_machine()
        } else {
            on_another_network()
        };
        let (link_kind, visits) = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let machines = open_two(&post, &secrets, surroundings)?;
            let [laptop, home] = &machines;
            if !is_chosen_first {
                choose(laptop, NetworkReach::SameNetworkOnly);
                choose(home, NetworkReach::SameNetworkOnly);
                pair(laptop, home)?;
            }
            choose(laptop, reaches[0]);
            choose(home, reaches[1]);
            if is_chosen_first {
                pair(laptop, home)?;
            }
            home.start_echoing();

            let dialed = laptop.dial(&home.address).await;
            let link_kind = dialed.ok().map(|link| link.link_kind());
            sleep(SILENCE).await;
            let visits = machines
                .each_ref()
                .map(|machine| post.was_visited_by(&machine.address));
            Ok::<_, PeerError>((link_kind, visits))
        })?;

        let may_leave =
            reaches.map(|reach| reach == NetworkReach::AnyNetwork);
        let expected = if is_near {
            Some(RunnerLink::LocalNetwork)
        } else if may_leave == [true, true] {
            Some(RunnerLink::OtherNetwork)
        } else {
            None
        };
        prop_assert_eq!(link_kind, expected);
        prop_assert_eq!(visits, may_leave);
    }

    #[test]
    fn test_set_reach_property_a_link_across_networks_ends_and_may_return(
        secrets in any_two_secrets(),
        is_laptop_kept_home in any::<bool>(),
    ) {
        let outcome = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, on_another_network())?;
            pair(&laptop, &home)?;
            home.start_echoing();
            let link = laptop.dial(&home.address).await?;
            let passed_before = passes(&link).await;

            let kept_home =
                if is_laptop_kept_home { &laptop } else { &home };
            choose(kept_home, NetworkReach::SameNetworkOnly);
            let kind_at_once = link.link_kind();
            let passed_while_off = passes(&link).await;
            let dialed_while_off = laptop.dial(&home.address).await.is_ok();

            choose(kept_home, NetworkReach::AnyNetwork);
            let returned = dial_until_linked(&laptop, &home).await?;
            Ok::<_, PeerError>((
                [passed_before, passed_while_off, dialed_while_off],
                kind_at_once,
                returned.link_kind(),
            ))
        })?;

        let (passed, kind_at_once, returned_kind) = outcome;
        prop_assert_eq!(passed, [true, false, false]);
        if is_laptop_kept_home {
            prop_assert_eq!(kind_at_once, RunnerLink::Unreachable);
        }
        prop_assert_eq!(returned_kind, RunnerLink::OtherNetwork);
    }

    #[test]
    fn test_set_reach_property_a_link_at_home_never_notices(
        secrets in any_two_secrets(),
        reaches in prop::collection::vec(any_reach(), 1..MOST_CHOICES),
    ) {
        let (passed, link_kind) = build_runtime()?.block_on(async {
            let post = RelayPost::open().await?;
            let [laptop, home] =
                open_two(&post, &secrets, inside_own_machine())?;
            pair(&laptop, &home)?;
            home.start_echoing();
            let link = laptop.dial(&home.address).await?;
            let mut passed = Vec::new();
            for reach in &reaches {
                choose(&laptop, *reach);
                choose(&home, *reach);
                passed.push(passes(&link).await);
            }
            Ok::<_, PeerError>((passed, link.link_kind()))
        })?;

        prop_assert_eq!(passed, vec![true; reaches.len()]);
        prop_assert_eq!(link_kind, RunnerLink::LocalNetwork);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHOICE_CASES))]

    #[test]
    fn test_reach_property_names_the_latest_choice(
        secret in any_secret(),
        reaches in prop::collection::vec(any_reach(), 0..MOST_CHOICES),
    ) {
        let runtime = build_runtime()?;
        let _entered = runtime.enter();
        let machine = Machine::open(&secret, OWN_IP)?;
        let mut named_reaches = vec![machine.front_door.reach()];
        for reach in &reaches {
            choose(&machine, *reach);
            named_reaches.push(machine.front_door.reach());
        }

        let chosen_reaches = [vec![NetworkReach::AnyNetwork], reaches].concat();
        prop_assert_eq!(named_reaches, chosen_reaches);
    }
}
