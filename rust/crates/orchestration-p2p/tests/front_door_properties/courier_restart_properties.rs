use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_connection::PeerConnection;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::runtime::{Builder, Runtime};
use tokio::time::{sleep, timeout};

use crate::courier_properties::any_two_secrets;
use crate::linked_pair::on_another_network;
use crate::own_machine::inside_own_machine;
use crate::relay_post::RelayPost;
use crate::town::{Machine, build_runtime, hear_echo};

const RESTART_CASES: u32 = 4;
const LONGEST_REST_MILLISECONDS: u64 = 3_000;
const LONGEST_SEARCH: Duration = Duration::from_secs(8);
const MESSAGE: &[u8] = b"back again";

/// A computer whose program can end without saying goodbye to anyone.
struct MortalMachine {
    runtime: Option<Runtime>,
    machine: Machine,
}

impl MortalMachine {
    fn start(
        post: &RelayPost,
        secret: &EndpointSecret,
        friend: &Machine,
    ) -> Result<Self, PeerError> {
        let runtime = build_background_runtime()?;
        let entered = runtime.enter();
        let machine = post.open_machine(secret, inside_own_machine())?;
        machine.endpoint.know_only(from_ref(&friend.address))?;
        machine.start_echoing();
        drop(entered);
        Ok(Self {
            runtime: Some(runtime),
            machine,
        })
    }
}

impl Drop for MortalMachine {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}

fn build_background_runtime() -> Result<Runtime, PeerError> {
    Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .map_err(PeerError::Socket)
}

async fn dial_until_answered(
    laptop: &Machine,
    home: &Machine,
) -> PeerConnection {
    loop {
        if let Ok(link) = laptop.dial(&home.address).await {
            return link;
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RESTART_CASES))]

    #[test]
    fn test_connect_property_a_machine_that_died_is_soon_reached_again(
        secrets in any_two_secrets(),
        rest_milliseconds in 0..LONGEST_REST_MILLISECONDS,
    ) {
        let echo = build_runtime()?.block_on(async {
            let [laptop_secret, home_secret] = &secrets;
            let post = RelayPost::open().await?;
            let laptop =
                post.open_machine(laptop_secret, on_another_network())?;
            let home = MortalMachine::start(&post, home_secret, &laptop)?;
            laptop.endpoint.know_only(from_ref(&home.machine.address))?;
            let link = laptop.dial(&home.machine.address).await?;
            hear_echo(&link, MESSAGE).await?;

            drop(home);
            sleep(Duration::from_millis(rest_milliseconds)).await;
            let home = MortalMachine::start(&post, home_secret, &laptop)?;
            let search = dial_until_answered(&laptop, &home.machine);
            let link = timeout(LONGEST_SEARCH, search)
                .await
                .map_err(|_| PeerError::Unreachable)?;
            hear_echo(&link, MESSAGE).await
        })?;

        prop_assert_eq!(echo, MESSAGE);
    }
}
