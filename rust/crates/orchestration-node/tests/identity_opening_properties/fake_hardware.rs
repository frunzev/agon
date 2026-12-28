use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use orchestration_core::device::HardwareKeyKind;
use orchestration_node::identity_store::{IdentityStoreError, SecureHardware};
use orchestration_node::node::Node;
use orchestration_node::node_configuration::{
    IdentityStoreChoice, NodeConfiguration,
};
use proptest::prelude::*;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;
use zeroize::Zeroizing;

use crate::identity_opening_properties::identity_files::{
    STORE_KEY_LENGTH, StoreKey,
};
use crate::support::bare_node::configure_bare_node;
use crate::support::hardware_node::NodeHardware;
use crate::support::test_device::fail;

pub const HARDWARE_FAULT: &str = "the fake chip is broken";

#[derive(Clone, Copy, Debug)]
pub enum ChipHealth {
    Working,
    MakesNoKey,
    DerivesNoKey,
}

#[derive(Clone, Debug)]
pub struct FakeHardware {
    pub key_kind: HardwareKeyKind,
    pub chip_secret: StoreKey,
    pub health: ChipHealth,
}

impl FakeHardware {
    pub fn share(&self) -> Arc<dyn SecureHardware> {
        Arc::new(self.clone())
    }
}

impl SecureHardware for FakeHardware {
    fn key_kind(&self) -> HardwareKeyKind {
        self.key_kind
    }

    fn make_key(&self) -> Result<Vec<u8>, IdentityStoreError> {
        match self.health {
            ChipHealth::MakesNoKey => Err(report_fault()),
            ChipHealth::Working | ChipHealth::DerivesNoKey => {
                Ok(self.chip_secret.to_vec())
            }
        }
    }

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, IdentityStoreError> {
        let is_own_handle = key_handle == self.chip_secret;
        match self.health {
            ChipHealth::Working if is_own_handle => {
                Ok(Zeroizing::new(self.chip_secret))
            }
            _ => Err(report_fault()),
        }
    }
}

#[derive(Debug)]
pub struct StumblingHardware {
    chip: FakeHardware,
    failing_request: usize,
    request_count: AtomicUsize,
}

impl StumblingHardware {
    pub fn new(chip: FakeHardware, failing_request: usize) -> Self {
        Self {
            chip,
            failing_request,
            request_count: AtomicUsize::new(0),
        }
    }
}

impl SecureHardware for StumblingHardware {
    fn key_kind(&self) -> HardwareKeyKind {
        self.chip.key_kind()
    }

    fn make_key(&self) -> Result<Vec<u8>, IdentityStoreError> {
        self.chip.make_key()
    }

    fn derive_store_key(
        &self,
        key_handle: &[u8],
    ) -> Result<Zeroizing<[u8; STORE_KEY_LENGTH]>, IdentityStoreError> {
        let request_number = self.request_count.fetch_add(1, Ordering::SeqCst);
        if request_number == self.failing_request {
            return Err(report_fault());
        }
        self.chip.derive_store_key(key_handle)
    }
}

fn report_fault() -> IdentityStoreError {
    IdentityStoreError::SecureHardware(HARDWARE_FAULT.to_owned())
}

pub fn open_preferring_hardware(
    directory: &TempDir,
    hardware: NodeHardware,
) -> Result<Node, TestCaseError> {
    let configuration = NodeConfiguration {
        identity_store: IdentityStoreChoice::HardwareOrFile,
        ..configure_bare_node(directory.path())
    };
    Node::open_on_hardware(&configuration, hardware).map_err(fail)
}

pub fn create_device_id(node: &Node) -> Result<String, TestCaseError> {
    let identity = node.find_or_create_identity().map_err(fail)?;
    Ok(identity.device_id().0)
}

pub fn working_hardware() -> impl Strategy<Value = FakeHardware> {
    let key_kinds = prop_oneof![
        Just(HardwareKeyKind::SecureEnclave),
        Just(HardwareKeyKind::Tpm),
        Just(HardwareKeyKind::StrongBox),
    ];
    (key_kinds, any::<StoreKey>()).prop_map(|(key_kind, chip_secret)| {
        FakeHardware {
            key_kind,
            chip_secret,
            health: ChipHealth::Working,
        }
    })
}

pub fn broken_hardware() -> impl Strategy<Value = FakeHardware> {
    let faults = prop_oneof![
        Just(ChipHealth::MakesNoKey),
        Just(ChipHealth::DerivesNoKey),
    ];
    (working_hardware(), faults)
        .prop_map(|(hardware, health)| FakeHardware { health, ..hardware })
}
