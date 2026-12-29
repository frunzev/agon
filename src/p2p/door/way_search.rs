use std::sync::Weak;
use std::time::Duration;

use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use tokio::time::{Instant, interval, interval_at, sleep, timeout};

use super::Door;
use crate::inner_address::courier_place_of;
use crate::open_connections::OpenConnection;
use crate::peer_error::PeerError;
use crate::sealed_datagram::read_clock;
use crate::silence::Silence;

const GREETING_INTERVAL: Duration = Duration::from_millis(500);
const REACHING_LIMIT: Duration = Duration::from_secs(5);
const GREETINGS_BEFORE_COURIER: usize = 2;
const HANDSHAKE_PATIENCE: Duration = Duration::from_secs(1);
const LISTENING_INTERVAL: Duration = Duration::from_millis(500);
const LONGEST_SILENCE: Duration = Duration::from_secs(2);

impl Door {
    pub(crate) async fn reach(
        &self,
        peer: &PeerAddress,
        may_leave_network: bool,
    ) -> Result<(), PeerError> {
        self.way_out
            .socket()
            .wait_until_writable()
            .await
            .map_err(PeerError::Socket)?;
        let mut reached_peers = self.reached_peers.subscribe();
        let mut greeting_times = interval(GREETING_INTERVAL);
        let search = async {
            let mut greeting_count = 0;
            loop {
                tokio::select! {
                    _ = greeting_times.tick() => {
                        let near_place_count = self.greet_nearby(peer)?;
                        let is_silent_nearby = near_place_count == 0
                            || greeting_count >= GREETINGS_BEFORE_COURIER;
                        if may_leave_network && is_silent_nearby {
                            self.greet_by_courier(peer)?;
                        }
                        greeting_count += 1;
                    }
                    reached_key = reached_peers.recv() => {
                        if reached_key == Ok(peer.endpoint_public_key) {
                            return Ok(());
                        }
                    }
                }
            }
        };
        timeout(REACHING_LIMIT, search)
            .await
            .unwrap_or(Err(PeerError::Unreachable))
    }

    pub(crate) async fn search_during_handshake(
        &self,
        peer: &PeerAddress,
    ) -> PeerError {
        let first_search = Instant::now() + HANDSHAKE_PATIENCE;
        let mut greeting_times = interval_at(first_search, GREETING_INTERVAL);
        loop {
            greeting_times.tick().await;
            if let Err(problem) = self.greet_everywhere(peer) {
                return problem;
            }
        }
    }

    fn greet_everywhere(&self, peer: &PeerAddress) -> Result<(), PeerError> {
        self.greet_nearby(peer)?;
        self.greet_by_courier(peer)
    }

    fn greet_nearby(&self, peer: &PeerAddress) -> Result<usize, PeerError> {
        let now = read_clock()?;
        let peer_key = &peer.endpoint_public_key;
        let mut doorkeeper = self.doorkeeper();
        let surroundings = self.way_out.socket().surroundings();
        let mut places = peer.direct_addresses.clone();
        places.extend(doorkeeper.places_of(peer_key));
        let places = surroundings.choose_places(&places);
        drop(surroundings);

        for place in &places {
            let greeting = doorkeeper.greet(peer_key, *place, now)?;
            self.post(greeting.as_slice())?;
        }
        Ok(places.len())
    }

    fn greet_by_courier(&self, peer: &PeerAddress) -> Result<(), PeerError> {
        if !self.has_running_courier() || peer.courier_public_key == NO_COURIER
        {
            return Ok(());
        }
        let place = courier_place_of(&peer.courier_public_key);
        let peer_key = &peer.endpoint_public_key;
        let greeting =
            self.doorkeeper().greet(peer_key, place, read_clock()?)?;
        self.post(greeting.as_slice())
    }
}

pub(crate) async fn keep_a_way_open(
    door: Weak<Door>,
    connection: Weak<OpenConnection>,
) {
    let mut silence = Silence::default();
    loop {
        sleep(LISTENING_INTERVAL).await;
        let (Some(door), Some(connection)) =
            (door.upgrade(), connection.upgrade())
        else {
            return;
        };
        if connection.is_closed() {
            return;
        }
        let silent_time =
            silence.measure(connection.count_exchange(), Instant::now());
        if silent_time < LONGEST_SILENCE {
            continue;
        }
        let peer = door.known_address(&connection.remote_public_key);
        if let Some(peer) = peer {
            let _is_searching = door.greet_everywhere(&peer).is_ok();
        }
    }
}
