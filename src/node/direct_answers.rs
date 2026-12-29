use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard, PoisonError};

use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_p2p::front_door::FrontDoor;

type DeviceAddresses = BTreeMap<DeviceId, PeerAddress>;

#[derive(Debug)]
pub struct DirectAnswers {
    front_door: FrontDoor,
    device_addresses: Mutex<DeviceAddresses>,
}

impl DirectAnswers {
    #[must_use]
    pub fn new(front_door: FrontDoor) -> Self {
        Self {
            front_door,
            device_addresses: Mutex::default(),
        }
    }

    pub fn note_devices(&self, device_addresses: DeviceAddresses) {
        *self.lock_device_addresses() = device_addresses;
    }

    #[must_use]
    pub fn list_answering_devices(&self) -> BTreeSet<DeviceId> {
        let mut answering_devices = BTreeSet::new();
        for (device_id, address) in self.lock_device_addresses().iter() {
            if self.front_door.has_answered(&address.endpoint_public_key) {
                answering_devices.insert(device_id.clone());
            }
        }
        answering_devices
    }

    fn lock_device_addresses(&self) -> MutexGuard<'_, DeviceAddresses> {
        self.device_addresses
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
