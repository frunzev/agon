use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::time::{Instant, pause, timeout};

use crate::any_secret::any_secret;
use crate::roads::{Loss, build_deaf_road};
use crate::town::{any_own_ip, build_runtime, open_pair};

const LIMIT_CASES: u32 = 6;
const LINKING_LIMIT: Duration = Duration::from_secs(11);
const SILENCE_LIMIT: Duration = Duration::from_secs(30);
const PATIENCE: Duration = Duration::from_secs(60);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LIMIT_CASES))]

    #[test]
    fn test_connect_property_an_unfinished_link_is_given_up_in_time(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (dialed, waited) = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            let road = build_deaf_road(home.place(), Loss::Homeward)
                .await
                .map_err(PeerError::Stream)?;
            let mut far_home = home.address.clone();
            far_home.direct_addresses = vec![road.entrance];
            let started_at = Instant::now();
            let dialed = laptop.dial_in_vain(&far_home).await;
            Ok::<_, PeerError>((dialed, started_at.elapsed()))
        })?;

        prop_assert!(dialed.is_err());
        prop_assert!(waited <= LINKING_LIMIT, "{waited:?}");
    }

    #[test]
    fn test_closed_property_a_link_to_a_vanished_device_ends_soon(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let waited = build_runtime()?.block_on(async {
            let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;
            let _dialed = laptop.dial(&home.address).await?;
            let link = home.endpoint.accept().await?;
            home.endpoint.know_only(from_ref(&laptop.address))?;
            laptop.endpoint.know_only(&[])?;
            pause();
            let started_at = Instant::now();
            let _is_ended = timeout(PATIENCE, link.closed()).await;
            Ok::<_, PeerError>(started_at.elapsed())
        })?;

        prop_assert!(waited <= SILENCE_LIMIT, "{waited:?}");
    }
}
