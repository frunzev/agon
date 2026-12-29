use std::collections::BTreeMap;
use std::fmt;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};
use std::time::Duration;

use iroh::defaults::prod::default_relay_map;
use iroh::endpoint::{Incoming, IncomingAddr};
use iroh::{Endpoint, EndpointId, SecretKey};
pub use iroh::{RelayMap, RelayUrl};
use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use tokio::runtime::Handle;
use tokio::sync::{OnceCell, mpsc};
use tokio::task::{JoinHandle, JoinSet};
use tokio::time::sleep;

use crate::courier_endpoint::{call_customer, open_courier_endpoint};
use crate::courier_ride::{CourierArrival, ride};
use crate::doorkeeper::Letter;
use crate::endpoint_keys::EndpointKeys;
use crate::inner_address::courier_place_of;

const WAITING_LETTER_LIMIT: usize = 64;
const PLACES_FOR_SHORT_LETTERS: usize = 32;
const LONGEST_SHORT_LETTER: usize = 512;
const RIDES_PER_CUSTOMER: usize = 16;
const OPENING_PAUSE: Duration = Duration::from_secs(5);

type Letters = mpsc::Receiver<Vec<u8>>;

#[must_use]
pub fn public_relays() -> RelayMap {
    default_relay_map()
}

/// Keeps places free for typed keys and receipts while a long copy fills a
/// slow line.
#[must_use]
pub fn finds_room(letter_length: usize, free_places: usize) -> bool {
    letter_length <= LONGEST_SHORT_LETTER
        || free_places > PLACES_FOR_SHORT_LETTERS
}

struct Customer {
    key: EndpointId,
    outbox: mpsc::Sender<Vec<u8>>,
    rides: JoinSet<()>,
}

impl Customer {
    fn new(key: EndpointId) -> Self {
        let (outbox, _) = mpsc::channel(WAITING_LETTER_LIMIT);
        Self {
            key,
            outbox,
            rides: JoinSet::new(),
        }
    }

    fn has_room(&mut self) -> bool {
        self.clear_ended_rides();
        self.rides.len() < RIDES_PER_CUSTOMER
    }

    fn start_ride(&mut self, ride: impl Future<Output = ()> + Send + 'static) {
        self.clear_ended_rides();
        self.rides.spawn(ride);
    }

    // A set counts its ended tasks until they are joined.
    fn clear_ended_rides(&mut self) {
        while self.rides.try_join_next().is_some() {}
    }
}

struct CourierDesk {
    secret_key: SecretKey,
    relays: RelayMap,
    door_ip: IpAddr,
    endpoint: OnceCell<Endpoint>,
    customers: Mutex<BTreeMap<SocketAddr, Customer>>,
    arrivals: mpsc::Sender<CourierArrival>,
}

/// Lets iroh carry letters that this device has already sealed.
///
/// iroh gets a key of its own and never sees a device key or an open word.
pub(crate) struct Courier {
    desk: Arc<CourierDesk>,
    runtime: Handle,
    welcoming: OnceLock<JoinHandle<()>>,
}

impl fmt::Debug for Courier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Courier").finish_non_exhaustive()
    }
}

impl Drop for Courier {
    fn drop(&mut self) {
        self.dismiss_everyone();
    }
}

impl Courier {
    pub(crate) fn new(
        keys: &EndpointKeys,
        relays: RelayMap,
        door_ip: IpAddr,
        arrivals: mpsc::Sender<CourierArrival>,
    ) -> Self {
        let secret_key = SecretKey::from_bytes(keys.courier_key().as_bytes());
        let desk = CourierDesk {
            secret_key,
            relays,
            door_ip,
            endpoint: OnceCell::new(),
            customers: Mutex::default(),
            arrivals,
        };
        Self {
            desk: Arc::new(desk),
            runtime: Handle::current(),
            welcoming: OnceLock::new(),
        }
    }

    pub(crate) fn know_only(&self, peers: &[PeerAddress]) {
        let mut customers = self.desk.lock_customers();
        let mut left_customers = std::mem::take(&mut *customers);
        for peer in peers {
            let courier_key = &peer.courier_public_key;
            if *courier_key == NO_COURIER {
                continue;
            }
            let place = courier_place_of(courier_key);
            if let Some(customer) = left_customers.remove(&place) {
                customers.insert(place, customer);
            } else if let Ok(key) = EndpointId::from_bytes(courier_key) {
                customers.insert(place, Customer::new(key));
            }
        }

        // Nobody learns that this device exists before it has a peer.
        if !customers.is_empty() {
            self.welcoming.get_or_init(|| {
                let desk = Arc::clone(&self.desk);
                self.runtime.spawn(welcome_customers(desk))
            });
        }
    }

    pub(crate) fn send(&self, letter: &Letter) {
        let place = letter.route.remote;
        let mut customers = self.desk.lock_customers();
        let Some(customer) = customers.get_mut(&place) else {
            return;
        };
        if customer.outbox.is_closed() {
            let (outbox, letters) = mpsc::channel(WAITING_LETTER_LIMIT);
            customer.outbox = outbox;
            let desk = Arc::clone(&self.desk);
            let calling = desk.call(customer.key, place, letters);
            customer.start_ride(calling);
        }
        // A letter that finds no room is lost, like any other datagram.
        if finds_room(letter.datagram.len(), customer.outbox.capacity()) {
            let _is_waiting =
                customer.outbox.try_send(letter.datagram.clone());
        }
    }

    pub(crate) async fn close(&self) {
        self.dismiss_everyone();
        if let Some(endpoint) = self.desk.endpoint.get() {
            endpoint.close().await;
        }
    }

    fn dismiss_everyone(&self) {
        if let Some(welcoming) = self.welcoming.get() {
            welcoming.abort();
        }
        self.desk.lock_customers().clear();
    }
}

impl CourierDesk {
    fn lock_customers(
        &self,
    ) -> MutexGuard<'_, BTreeMap<SocketAddr, Customer>> {
        self.customers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    async fn endpoint(&self) -> Option<&Endpoint> {
        let opening = || {
            let relays = self.relays.clone();
            open_courier_endpoint(&self.secret_key, relays, self.door_ip)
        };
        self.endpoint.get_or_try_init(opening).await.ok()
    }

    async fn call(
        self: Arc<Self>,
        key: EndpointId,
        place: SocketAddr,
        letters: Letters,
    ) {
        let Some(endpoint) = self.endpoint().await else {
            return;
        };
        let called = call_customer(endpoint, key, &self.relays).await;
        if let Some(connection) = called {
            ride(connection, letters, place, &self.arrivals).await;
        }
    }

    fn welcome(self: &Arc<Self>, incoming: Incoming) {
        // Only the relay names the caller before anything is answered.
        let IncomingAddr::Relay { endpoint_id, .. } = incoming.remote_addr()
        else {
            return incoming.ignore();
        };
        let place = courier_place_of(endpoint_id.as_bytes());
        let mut customers = self.lock_customers();
        if let Some(customer) = customers.get_mut(&place)
            && customer.has_room()
        {
            let desk = Arc::clone(self);
            let key = customer.key;
            customer.start_ride(desk.answer(incoming, key, place));
        } else {
            incoming.ignore();
        }
    }

    async fn answer(
        self: Arc<Self>,
        incoming: Incoming,
        key: EndpointId,
        place: SocketAddr,
    ) {
        let Ok(connection) = incoming.await else {
            return;
        };
        if connection.remote_id() != key {
            return;
        }

        let (outbox, letters) = mpsc::channel(WAITING_LETTER_LIMIT);
        if let Some(customer) = self.lock_customers().get_mut(&place) {
            customer.outbox = outbox;
        }
        ride(connection, letters, place, &self.arrivals).await;
    }
}

async fn welcome_customers(desk: Arc<CourierDesk>) {
    let endpoint = loop {
        match desk.endpoint().await {
            Some(endpoint) => break endpoint,
            None => sleep(OPENING_PAUSE).await,
        }
    };
    while let Some(incoming) = endpoint.accept().await {
        desk.welcome(incoming);
    }
}
