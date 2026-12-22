use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::test_runner::TestCaseError;
use serde_json::Value;

use crate::pairing_desk::{
    BareDevice, LocalAppServer, PairingAction, fail, start_pairing,
};
use crate::pairing_sequences::{PairingObservation, observe_pairing_actions};

#[derive(Debug)]
pub struct ServedDevice {
    pub device: BareDevice,
    _server: LocalAppServer,
}

impl ServedDevice {
    pub fn open(peer_relay: PeerRelayChoice) -> Result<Self, TestCaseError> {
        let server = LocalAppServer::start().map_err(fail)?;
        let device = BareDevice::open_with_account(&server, peer_relay)
            .map_err(fail)?;
        Ok(Self {
            device,
            _server: server,
        })
    }

    pub fn start_session(&self) -> Result<Value, TestCaseError> {
        start_pairing(&self.device).map_err(fail)
    }
}

pub fn observe_served_device(
    peer_relay: PeerRelayChoice,
    actions: &[PairingAction],
) -> Result<Vec<PairingObservation>, TestCaseError> {
    let served = ServedDevice::open(peer_relay)?;
    observe_pairing_actions(&served.device, actions).map_err(fail)
}
