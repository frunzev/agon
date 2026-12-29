use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use orchestration_core::peer_address::PeerAddress;
use quinn::{Endpoint, Incoming};
use tokio::sync::{Mutex, OwnedSemaphorePermit, Semaphore, mpsc};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::timeout;

use crate::door::Door;
use crate::inner_address::inner_address_of;
use crate::peer_connection::PeerConnection;
use crate::peer_error::PeerError;
use crate::secure_endpoint::SecureEndpoint;

const WAITING_CALLS_PER_PEER: usize = 16;
const OPEN_LINKS_PER_PEER: usize = 32;
const WELCOME_LIMIT: Duration = Duration::from_secs(10);

#[derive(Debug)]
struct WaitingGuest<Guest> {
    guest: Guest,
    connection: PeerConnection,
    _place: OwnedSemaphorePermit,
}

#[derive(Debug)]
pub struct Reception<Guest> {
    pub(crate) endpoint: SecureEndpoint,
    guests: Mutex<mpsc::UnboundedReceiver<WaitingGuest<Guest>>>,
    receiving: JoinHandle<()>,
}

impl<Guest> Drop for Reception<Guest> {
    fn drop(&mut self) {
        self.receiving.abort();
    }
}

impl<Guest: Send + 'static> Reception<Guest> {
    pub(crate) fn welcome_at<Welcome, Welcoming>(
        endpoint: SecureEndpoint,
        welcome: Welcome,
    ) -> Self
    where
        Welcome: Fn(PeerConnection) -> Welcoming + Copy + Send + 'static,
        Welcoming: Future<Output = Result<Guest, PeerError>> + Send + 'static,
    {
        let (waiting_guests, guests) = mpsc::unbounded_channel();
        let receiving = tokio::spawn(welcome_side_by_side(
            endpoint.quic_endpoint(),
            endpoint.door(),
            welcome,
            waiting_guests,
        ));
        Self {
            endpoint,
            guests: Mutex::new(guests),
            receiving,
        }
    }

    pub fn know_only(&self, peers: &[PeerAddress]) -> Result<(), PeerError> {
        self.endpoint.know_only(peers)
    }

    pub async fn accept(&self) -> Result<Guest, PeerError> {
        let mut guests = self.guests.lock().await;
        while let Some(waiting) = guests.recv().await {
            if !waiting.connection.is_closed_by_this_device() {
                return Ok(waiting.guest);
            }
        }
        Err(PeerError::EndpointClosed)
    }

    pub async fn close(&self) {
        self.endpoint.close().await;
    }
}

async fn welcome_side_by_side<Guest, Welcome, Welcoming>(
    endpoint: Endpoint,
    door: Arc<Door>,
    welcome: Welcome,
    waiting_guests: mpsc::UnboundedSender<WaitingGuest<Guest>>,
) where
    Guest: Send + 'static,
    Welcome: Fn(PeerConnection) -> Welcoming + Copy + Send + 'static,
    Welcoming: Future<Output = Result<Guest, PeerError>> + Send + 'static,
{
    let mut open_handshakes = JoinSet::new();
    let mut places_per_peer: HashMap<SocketAddr, Arc<Semaphore>> =
        HashMap::new();
    while let Some(incoming) = endpoint.accept().await {
        while open_handshakes.try_join_next().is_some() {}

        let caller = incoming.remote_address();
        let places = places_per_peer.entry(caller).or_insert_with(|| {
            Arc::new(Semaphore::new(WAITING_CALLS_PER_PEER))
        });
        let place = Arc::clone(places).try_acquire_owned();
        let has_free_link =
            door.count_connections_from(caller) < OPEN_LINKS_PER_PEER;
        let (Ok(place), true) = (place, has_free_link) else {
            incoming.ignore();
            continue;
        };

        let door = Arc::clone(&door);
        let waiting_guests = waiting_guests.clone();
        open_handshakes.spawn(async move {
            let finishing = finish_handshake(incoming, door, welcome);
            if let Ok(Ok((guest, connection))) =
                timeout(WELCOME_LIMIT, finishing).await
            {
                let _is_waiting = waiting_guests.send(WaitingGuest {
                    guest,
                    connection,
                    _place: place,
                });
            }
        });
    }
}

async fn finish_handshake<Guest, Welcoming>(
    incoming: Incoming,
    door: Arc<Door>,
    welcome: impl Fn(PeerConnection) -> Welcoming,
) -> Result<(Guest, PeerConnection), PeerError>
where
    Welcoming: Future<Output = Result<Guest, PeerError>>,
{
    let caller = incoming.remote_address();
    let connection = PeerConnection::new(incoming.await?, door)?;
    let proven_address = inner_address_of(&connection.remote_public_key());
    if proven_address != caller {
        connection.cut_off();
        return Err(PeerError::InvalidPublicKey);
    }
    let guest = welcome(connection.clone()).await?;
    Ok((guest, connection))
}
