use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use iroh::endpoint::{Incoming, IncomingAddr};
use iroh::{Endpoint, EndpointId, RelayMap, SecretKey};
use tokio::sync::{OnceCell, mpsc};
use tokio::task::JoinSet;
use tokio::time::sleep;

use super::WAITING_LETTER_LIMIT;
use crate::courier_endpoint::{call_customer, open_courier_endpoint};
use crate::courier_ride::{CourierArrival, ride};
use crate::inner_address::courier_place_of;

const RIDES_PER_CUSTOMER: usize = 16;
const OPENING_PAUSE: Duration = Duration::from_secs(5);

type Letters = mpsc::Receiver<Vec<u8>>;

pub(super) struct Customer {
    pub(super) key: EndpointId,
    pub(super) outbox: mpsc::Sender<Vec<u8>>,
    rides: JoinSet<()>,
}

impl Customer {
    pub(super) fn new(key: EndpointId) -> Self {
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

    pub(super) fn start_ride(
        &mut self,
        ride: impl Future<Output = ()> + Send + 'static,
    ) {
        self.clear_ended_rides();
        self.rides.spawn(ride);
    }

    fn clear_ended_rides(&mut self) {
        while self.rides.try_join_next().is_some() {}
    }
}

pub(super) struct CourierDesk {
    pub(super) secret_key: SecretKey,
    pub(super) relays: RelayMap,
    pub(super) endpoint: OnceCell<Endpoint>,
    pub(super) customers: Mutex<BTreeMap<SocketAddr, Customer>>,
    pub(super) arrivals: mpsc::Sender<CourierArrival>,
}

impl CourierDesk {
    pub(super) fn lock_customers(
        &self,
    ) -> MutexGuard<'_, BTreeMap<SocketAddr, Customer>> {
        self.customers
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    async fn endpoint(&self) -> Option<&Endpoint> {
        let opening = || {
            let relays = self.relays.clone();
            open_courier_endpoint(&self.secret_key, relays)
        };
        self.endpoint.get_or_try_init(opening).await.ok()
    }

    pub(super) async fn call(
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

pub(super) async fn welcome_customers(desk: Arc<CourierDesk>) {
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
