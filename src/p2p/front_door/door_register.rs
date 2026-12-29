use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use tokio::sync::mpsc;

use crate::courier_ride::CourierArrival;
use crate::door::{Door, InnerPacket};
use crate::doorkeeper::Route;
use crate::outer_socket::{LARGEST_ARRIVAL, OuterArrival, OuterSocket};
use crate::peer_error::PeerError;

const SHORTEST_STEP: usize = 1;

#[derive(Debug)]
pub(super) struct RegisteredDoor {
    pub(super) door: Weak<Door>,
    pub(super) packets: mpsc::Sender<InnerPacket>,
}

pub(super) type DoorRegister = Arc<Mutex<Vec<RegisteredDoor>>>;

pub(super) async fn receive_until_failure(
    socket: OuterSocket,
    doors: DoorRegister,
) {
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

pub(super) async fn receive_from_courier(
    door: Weak<Door>,
    packets: mpsc::WeakSender<InnerPacket>,
    mut carried_letters: mpsc::Receiver<CourierArrival>,
) {
    while let Some(arrival) = carried_letters.recv().await {
        let (Some(door), Some(packets)) = (door.upgrade(), packets.upgrade())
        else {
            return;
        };
        let route = Route {
            remote: arrival.place,
            local: None,
        };
        if let Ok(Some(packet)) = door.receive(&arrival.datagram, route) {
            let _is_queued = packets.try_send(packet);
        }
    }
}

pub(super) fn lock_register(
    doors: &DoorRegister,
) -> MutexGuard<'_, Vec<RegisteredDoor>> {
    doors.lock().unwrap_or_else(PoisonError::into_inner)
}
