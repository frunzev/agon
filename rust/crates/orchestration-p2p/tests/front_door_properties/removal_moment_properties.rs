use std::net::IpAddr;
use std::pin::pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::time::{sleep, timeout};

use crate::any_secret::any_secret;
use crate::town::{any_own_ip, build_runtime, open_pair};

const MOMENT_CASES: u32 = 24;
const MOST_STEPS: usize = 5;
const STEP_TIME: Duration = Duration::from_millis(20);
const PATIENCE: Duration = Duration::from_millis(300);

async fn is_linked_despite_removal_after(
    secrets: [EndpointSecret; 2],
    ip: IpAddr,
    step_count: usize,
) -> Result<bool, PeerError> {
    let [home_secret, laptop_secret] = secrets;
    let (laptop, home) = open_pair(&laptop_secret, &home_secret, ip)?;

    let mut dialing = pin!(home.dial(&laptop.address));
    let mut finished_link = None;
    for _ in 0..step_count {
        let mut context = Context::from_waker(Waker::noop());
        if let Poll::Ready(link) = dialing.as_mut().poll(&mut context) {
            finished_link = Some(link?);
            break;
        }
        sleep(STEP_TIME).await;
    }

    home.endpoint.know_only(&[])?;

    if finished_link.is_none()
        && let Ok(Ok(link)) = timeout(PATIENCE, dialing).await
    {
        finished_link = Some(link);
    }
    Ok(finished_link.is_some_and(|link| !link.is_closed()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MOMENT_CASES))]

    #[test]
    fn test_know_only_property_removal_works_at_any_moment_of_linking(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        step_count in 0..=MOST_STEPS,
    ) {
        let linking =
            is_linked_despite_removal_after(secrets, ip, step_count);

        let is_linked = build_runtime()?.block_on(linking)?;

        prop_assert!(!is_linked);
    }
}
