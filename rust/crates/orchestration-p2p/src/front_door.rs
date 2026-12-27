use std::collections::BTreeSet;
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use quinn::AsyncUdpSocket;
use tokio::sync::mpsc;
use tokio::task::{JoinHandle, JoinSet};

use crate::door::{Door, InnerPacket};
use crate::endpoint_keys::EndpointKeys;
use crate::network::Network;
use crate::outer_socket::{
    LARGEST_ARRIVAL, OuterArrival, OuterSocket, bind_near,
};
use crate::peer_error::PeerError;
use crate::surroundings::{NetworkReach, Surroundings};

const WAITING_PACKET_LIMIT: usize = 1024;
const SHORTEST_STEP: usize = 1;

#[derive(Debug)]
struct RegisteredDoor {
    door: Weak<Door>,
    packets: mpsc::Sender<InnerPacket>,
}

type DoorRegister = Arc<Mutex<Vec<RegisteredDoor>>>;
type EndpointPublicKeys = BTreeSet<[u8; ENDPOINT_PUBLIC_KEY_LENGTH]>;

#[derive(Debug)]
struct SharedFrontDoor {
    socket: OuterSocket,
    doors: DoorRegister,
    receiving: JoinHandle<()>,
    answering_keys: Mutex<EndpointPublicKeys>,
}

impl Drop for SharedFrontDoor {
    fn drop(&mut self) {
        self.receiving.abort();
    }
}

#[derive(Clone, Debug)]
pub struct FrontDoor {
    shared: Arc<SharedFrontDoor>,
}

impl FrontDoor {
    pub fn open(
        ip: IpAddr,
        preferred_ports: &[u16],
        surroundings: Surroundings,
    ) -> Result<Self, PeerError> {
        let socket =
            bind_near(ip, preferred_ports).map_err(PeerError::Socket)?;
        Self::open_on(socket, surroundings)
    }

    pub fn open_on(
        socket: Arc<dyn AsyncUdpSocket>,
        surroundings: Surroundings,
    ) -> Result<Self, PeerError> {
        let socket = OuterSocket::new(socket, surroundings)
            .map_err(PeerError::Socket)?;
        let doors = DoorRegister::default();
        let receiving = tokio::spawn(receive_until_failure(
            socket.clone(),
            Arc::clone(&doors),
        ));
        Ok(Self {
            shared: Arc::new(SharedFrontDoor {
                socket,
                doors,
                receiving,
                answering_keys: Mutex::default(),
            }),
        })
    }

    #[must_use]
    pub fn place(&self) -> SocketAddr {
        self.shared.socket.place()
    }

    #[must_use]
    pub fn own_places(&self) -> Vec<SocketAddr> {
        let port = self.place().port();
        self.socket().surroundings().own_places(port)
    }

    #[must_use]
    pub fn set_networks(&self, networks: Vec<Network>) -> bool {
        let mut surroundings = self.socket().surroundings();
        let has_moved = surroundings.networks != networks;
        surroundings.networks = networks;
        drop(surroundings);

        if has_moved {
            for door in self.open_doors() {
                door.note_own_places();
            }
        }
        has_moved
    }

    pub async fn find_known_devices(&self) {
        let mut searches = JoinSet::new();
        for door in self.open_doors() {
            for address in door.known_addresses() {
                let door = Arc::clone(&door);
                searches.spawn(async move {
                    let has_answered = door.reach(&address).await.is_ok();
                    has_answered.then_some(address.endpoint_public_key)
                });
            }
        }

        let mut answering_keys = EndpointPublicKeys::new();
        while let Some(search) = searches.join_next().await {
            if let Ok(Some(answering_key)) = search {
                answering_keys.insert(answering_key);
            }
        }
        *self.lock_answering_keys() = answering_keys;
    }

    #[must_use]
    pub fn has_answered(
        &self,
        endpoint_public_key: &[u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> bool {
        self.lock_answering_keys().contains(endpoint_public_key)
    }

    #[must_use]
    pub fn reach(&self) -> NetworkReach {
        self.socket().surroundings().reach
    }

    #[must_use]
    pub fn allows(&self, ip: IpAddr) -> bool {
        self.socket().surroundings().allows(ip)
    }

    #[must_use]
    pub fn shares_network_with(&self, ip: IpAddr) -> bool {
        self.socket().surroundings().shares_network_with(ip)
    }

    pub fn set_reach(&self, reach: NetworkReach) {
        self.socket().surroundings().reach = reach;
    }

    pub(crate) fn socket(&self) -> &OuterSocket {
        &self.shared.socket
    }

    fn lock_answering_keys(&self) -> MutexGuard<'_, EndpointPublicKeys> {
        self.shared
            .answering_keys
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn open_doors(&self) -> Vec<Arc<Door>> {
        let mut open_doors = Vec::new();
        for registered in lock_register(&self.shared.doors).iter() {
            open_doors.extend(registered.door.upgrade());
        }
        open_doors
    }

    pub(crate) fn add_door(
        &self,
        keys: EndpointKeys,
    ) -> Result<Arc<Door>, PeerError> {
        let (packets, waiting_packets) = mpsc::channel(WAITING_PACKET_LIMIT);
        let door = Arc::new(Door::new(keys, self.clone(), waiting_packets)?);
        let mut register = lock_register(&self.shared.doors);
        for registered in register.iter() {
            let is_same_key = registered.door.upgrade().is_some_and(|open| {
                open.endpoint_public_key == door.endpoint_public_key
            });
            if is_same_key {
                return Err(PeerError::KeyInUse);
            }
        }

        register.push(RegisteredDoor {
            door: Arc::downgrade(&door),
            packets,
        });
        drop(register);
        door.note_own_places();
        Ok(door)
    }

    pub(crate) fn remove_door(&self, leaving: &Door) {
        lock_register(&self.shared.doors).retain(|registered| {
            !std::ptr::eq(registered.door.as_ptr(), leaving)
        });
    }
}

async fn receive_until_failure(socket: OuterSocket, doors: DoorRegister) {
    let mut buffer = vec![0; LARGEST_ARRIVAL];
    while let Ok(arrival) = socket.receive(&mut buffer).await {
        if show_to_every_door(&doors, &arrival, &buffer).is_err() {
            break;
        }
    }
    lock_register(&doors).clear();
}

fn show_to_every_door(
    doors: &DoorRegister,
    arrival: &OuterArrival,
    buffer: &[u8],
) -> Result<(), PeerError> {
    let mut register = lock_register(doors);
    register.retain(|registered| registered.door.strong_count() > 0);

    let step = arrival.datagram_length.max(SHORTEST_STEP);
    for datagram in buffer[..arrival.length].chunks(step) {
        for registered in register.iter() {
            if let Some(door) = registered.door.upgrade()
                && let Some(packet) = door.receive(datagram, arrival.route)?
            {
                let _is_queued = registered.packets.try_send(packet);
            }
        }
    }
    Ok(())
}

fn lock_register(doors: &DoorRegister) -> MutexGuard<'_, Vec<RegisteredDoor>> {
    doors.lock().unwrap_or_else(PoisonError::into_inner)
}
