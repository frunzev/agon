use std::io;
use std::iter::repeat_n;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use iroh::endpoint::{Connection, presets};
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayMode, SecretKey, TransportAddr,
};
use orchestration_p2p::courier::{RelayMap, RelayUrl};
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_error::PeerError;
use rustls::crypto::aws_lc_rs::default_provider;
use tokio::time::sleep;

use crate::own_machine::OWN_IP;
use crate::town::ANY_PORT;

const COURIER_PROTOCOL: &[u8] = b"h3";
const LONGEST_LETTER: usize = 4096;
const LOOKING_PAUSE: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Debug, Default)]
pub enum Trick {
    #[default]
    None,
    Change {
        position: usize,
        difference: u8,
    },
    Repeat {
        copy_count: usize,
    },
}

#[derive(Debug, Default)]
pub struct Notebook {
    pub caller_count: usize,
    pub letters: Vec<Vec<u8>>,
    pub trick: Trick,
}

impl Notebook {
    fn play(&mut self, mut letter: Vec<u8>) -> Vec<Vec<u8>> {
        self.letters.push(letter.clone());
        match self.trick {
            Trick::None => vec![letter],
            Trick::Change {
                position,
                difference,
            } => {
                let position = position % letter.len().max(1);
                for byte in letter.iter_mut().skip(position).take(1) {
                    *byte ^= difference;
                }
                vec![letter]
            }
            Trick::Repeat { copy_count } => {
                Vec::from_iter(repeat_n(letter, 1 + copy_count))
            }
        }
    }
}

/// Stands for an iroh that is hostile through and through: both devices
/// take it for the courier of the other one, and it opens every ride.
pub struct FalseCourier {
    endpoint: Endpoint,
    notebook: Arc<Mutex<Notebook>>,
}

impl FalseCourier {
    pub async fn start(
        secret: [u8; 32],
        relays: &RelayMap,
        victims: [&PeerAddress; 2],
    ) -> Result<Self, PeerError> {
        let endpoint = open_iroh(secret, relays).await?;
        let notebook = Arc::new(Mutex::default());
        let couriers =
            [read_courier_key(victims[0])?, read_courier_key(victims[1])?];
        tokio::spawn(stand_between(
            endpoint.clone(),
            relays.clone(),
            couriers,
            Arc::clone(&notebook),
        ));
        Ok(Self { endpoint, notebook })
    }

    pub fn pose_as_courier_of(&self, victim: &PeerAddress) -> PeerAddress {
        PeerAddress {
            courier_public_key: *self.endpoint.id().as_bytes(),
            ..victim.clone()
        }
    }

    pub fn notebook(&self) -> MutexGuard<'_, Notebook> {
        lock(&self.notebook)
    }
}

pub async fn open_iroh(
    secret: [u8; 32],
    relays: &RelayMap,
) -> Result<Endpoint, PeerError> {
    Endpoint::builder(presets::Empty)
        .crypto_provider(Arc::new(default_provider()))
        .secret_key(SecretKey::from_bytes(&secret))
        .alpns(vec![COURIER_PROTOCOL.to_vec()])
        .relay_mode(RelayMode::Custom(relays.clone()))
        .clear_ip_transports()
        .bind_addr(SocketAddr::new(OWN_IP, ANY_PORT))
        .map_err(fail)?
        .bind()
        .await
        .map_err(fail)
}

pub async fn call_courier(
    endpoint: &Endpoint,
    relays: &RelayMap,
    courier_key: EndpointId,
) -> Result<Connection, PeerError> {
    let relay_urls: Vec<RelayUrl> = relays.urls();
    let places = relay_urls.into_iter().map(TransportAddr::Relay);
    call_at(endpoint, courier_key, places).await
}

pub async fn call_at(
    endpoint: &Endpoint,
    courier_key: EndpointId,
    places: impl IntoIterator<Item = TransportAddr>,
) -> Result<Connection, PeerError> {
    let address = EndpointAddr::from_parts(courier_key, places);
    endpoint
        .connect(address, COURIER_PROTOCOL)
        .await
        .map_err(fail)
}

pub async fn wait_for_direct_place(connection: &Connection) -> TransportAddr {
    loop {
        for path in connection.paths().iter() {
            if path.is_ip() {
                return path.remote_addr().clone();
            }
        }
        sleep(LOOKING_PAUSE).await;
    }
}

pub fn read_courier_key(
    address: &PeerAddress,
) -> Result<EndpointId, PeerError> {
    EndpointId::from_bytes(&address.courier_public_key).map_err(fail)
}

async fn stand_between(
    endpoint: Endpoint,
    relays: RelayMap,
    [first, second]: [EndpointId; 2],
    notebook: Arc<Mutex<Notebook>>,
) {
    while let Some(incoming) = endpoint.accept().await {
        lock(&notebook).caller_count += 1;
        let endpoint = endpoint.clone();
        let relays = relays.clone();
        let notebook = Arc::clone(&notebook);
        tokio::spawn(async move {
            let Ok(caller) = incoming.await else {
                return;
            };
            let called_key = if caller.remote_id() == first {
                second
            } else {
                first
            };
            let calling = call_courier(&endpoint, &relays, called_key);
            if let Ok(called) = calling.await {
                tokio::join!(
                    carry(&caller, &called, &notebook),
                    carry(&called, &caller, &notebook),
                );
            }
        });
    }
}

async fn carry(
    from: &Connection,
    to: &Connection,
    notebook: &Mutex<Notebook>,
) {
    while let Ok(mut stream) = from.accept_uni().await {
        let Ok(letter) = stream.read_to_end(LONGEST_LETTER).await else {
            continue;
        };
        let letters = lock(notebook).play(letter);
        for letter in letters {
            let Ok(mut stream) = to.open_uni().await else {
                return;
            };
            let _is_sent = stream.write_all(&letter).await.is_ok()
                && stream.finish().is_ok();
        }
    }
}

fn lock(notebook: &Mutex<Notebook>) -> MutexGuard<'_, Notebook> {
    notebook.lock().unwrap_or_else(PoisonError::into_inner)
}

fn fail(problem: impl std::error::Error + Send + Sync + 'static) -> PeerError {
    PeerError::Socket(io::Error::other(problem))
}
