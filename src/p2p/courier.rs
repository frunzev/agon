mod courier_desk;

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use iroh::defaults::prod::default_relay_map;
use iroh::{EndpointId, SecretKey};
pub use iroh::{RelayMap, RelayUrl};
use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use tokio::runtime::Handle;
use tokio::sync::{OnceCell, mpsc};
use tokio::task::JoinHandle;

use crate::courier::courier_desk::{CourierDesk, Customer, welcome_customers};
use crate::courier_ride::CourierArrival;
use crate::doorkeeper::Letter;
use crate::endpoint_keys::EndpointKeys;
use crate::inner_address::courier_place_of;

const WAITING_LETTER_LIMIT: usize = 64;
const PLACES_FOR_SHORT_LETTERS: usize = 32;
const LONGEST_SHORT_LETTER: usize = 512;

#[must_use]
pub fn public_relays() -> RelayMap {
    default_relay_map()
}

#[must_use]
pub fn finds_room(letter_length: usize, free_places: usize) -> bool {
    letter_length <= LONGEST_SHORT_LETTER
        || free_places > PLACES_FOR_SHORT_LETTERS
}

struct StaffedDesk {
    desk: Arc<CourierDesk>,
    welcoming: OnceLock<JoinHandle<()>>,
}

enum Service {
    Paused,
    Running(StaffedDesk),
    Ended,
}

pub(crate) struct Courier {
    secret_key: SecretKey,
    relays: RelayMap,
    arrivals: mpsc::Sender<CourierArrival>,
    runtime: Handle,
    service: Mutex<Service>,
}

impl fmt::Debug for Courier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Courier").finish_non_exhaustive()
    }
}

impl Drop for StaffedDesk {
    fn drop(&mut self) {
        self.dismiss_everyone();
    }
}

impl StaffedDesk {
    fn know_only(&self, peers: &[PeerAddress], runtime: &Handle) {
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

        if !customers.is_empty() {
            self.welcoming.get_or_init(|| {
                let desk = Arc::clone(&self.desk);
                runtime.spawn(welcome_customers(desk))
            });
        }
    }

    fn send(&self, letter: &Letter) {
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
        if finds_room(letter.datagram.len(), customer.outbox.capacity()) {
            let _is_waiting =
                customer.outbox.try_send(letter.datagram.clone());
        }
    }

    async fn close(self) {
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

impl Courier {
    pub(crate) fn new(
        keys: &EndpointKeys,
        relays: RelayMap,
        arrivals: mpsc::Sender<CourierArrival>,
    ) -> Self {
        Self {
            secret_key: SecretKey::from_bytes(keys.courier_key().as_bytes()),
            relays,
            arrivals,
            runtime: Handle::current(),
            service: Mutex::new(Service::Paused),
        }
    }

    pub(crate) fn is_running(&self) -> bool {
        matches!(*self.lock_service(), Service::Running(_))
    }

    pub(crate) fn serve_only(&self, peers: &[PeerAddress]) {
        let mut service = self.lock_service();
        if matches!(*service, Service::Paused) {
            *service = Service::Running(self.staff_desk());
        }
        if let Service::Running(desk) = &*service {
            desk.know_only(peers, &self.runtime);
        }
    }

    pub(crate) fn pause(&self) {
        let mut service = self.lock_service();
        if matches!(*service, Service::Running(_))
            && let Service::Running(desk) =
                std::mem::replace(&mut *service, Service::Paused)
        {
            self.runtime.spawn(desk.close());
        }
    }

    pub(crate) fn send(&self, letter: &Letter) {
        if let Service::Running(desk) = &*self.lock_service() {
            desk.send(letter);
        }
    }

    pub(crate) async fn close(&self) {
        let service =
            std::mem::replace(&mut *self.lock_service(), Service::Ended);
        if let Service::Running(desk) = service {
            desk.close().await;
        }
    }

    fn staff_desk(&self) -> StaffedDesk {
        StaffedDesk {
            desk: Arc::new(CourierDesk {
                secret_key: self.secret_key.clone(),
                relays: self.relays.clone(),
                endpoint: OnceCell::new(),
                customers: Mutex::default(),
                arrivals: self.arrivals.clone(),
            }),
            welcoming: OnceLock::new(),
        }
    }

    fn lock_service(&self) -> MutexGuard<'_, Service> {
        self.service.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
