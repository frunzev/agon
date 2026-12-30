use std::sync::Arc;

use zeroize::Zeroizing;

use super::encrypted_file_identity_store::EncryptedFileIdentityStore;
use super::file_identity_store::FileIdentityStore;
use super::hardware_sealed_store::HardwareSealedStore;
use super::keychain_identity_store::KeychainIdentityStore;
use super::secret_slots::SecretSlots;
use super::secure_hardware::SecureHardware;
use super::upgraded_store::UpgradedStore;
use super::{IdentityStore, IdentityStoreError};
use crate::devices::shared::{
    DeviceFiles, HardwareKeyKind, IdentityStoreChoice, NodeError,
};

const KEYCHAIN_SERVICE_NAME: &str = "agents-orchestration";

#[derive(Debug)]
pub enum KeyProtection {
    SealedByHardware {
        key_kind: HardwareKeyKind,
        sealed_store: HardwareSealedStore,
    },
    HardwareLeftUnused,
    WithoutHardware,
}

#[derive(Debug)]
pub struct OpenedStore {
    pub(crate) secrets: Arc<dyn IdentityStore>,
    pub(crate) key_protection: KeyProtection,
}

impl KeyProtection {
    pub(crate) fn key_kind(&self) -> HardwareKeyKind {
        match self {
            Self::SealedByHardware { key_kind, .. } => *key_kind,
            Self::HardwareLeftUnused | Self::WithoutHardware => {
                HardwareKeyKind::Software
            }
        }
    }
}

pub fn open_identity_store(
    choice: &IdentityStoreChoice,
    device_files: &DeviceFiles,
    hardware: Option<Arc<dyn SecureHardware>>,
) -> Result<OpenedStore, NodeError> {
    match choice {
        IdentityStoreChoice::Keychain => {
            let keychain =
                KeychainIdentityStore::open_platform(KEYCHAIN_SERVICE_NAME)?;
            Ok(prefer_hardware(keychain, device_files, hardware))
        }
        IdentityStoreChoice::HardwareOrFile => {
            let plain_file =
                FileIdentityStore::new(device_files.identity_path());
            Ok(prefer_hardware(plain_file, device_files, hardware))
        }
        IdentityStoreChoice::File => {
            let key_protection = match hardware {
                Some(_unused) => KeyProtection::HardwareLeftUnused,
                None => KeyProtection::WithoutHardware,
            };
            let plain_file =
                FileIdentityStore::new(device_files.identity_path());
            Ok(OpenedStore {
                secrets: Arc::new(plain_file),
                key_protection,
            })
        }
        IdentityStoreChoice::EncryptedFile { key } => {
            let key_bytes = Zeroizing::new(
                hex::decode(key)
                    .map_err(|_| IdentityStoreError::InvalidStoreKey)?,
            );
            let identity_path = device_files.sealed_identity_path();
            let encrypted_file =
                EncryptedFileIdentityStore::new(identity_path, &key_bytes)?;
            Ok(OpenedStore {
                secrets: Arc::new(encrypted_file),
                key_protection: KeyProtection::WithoutHardware,
            })
        }
    }
}

fn prefer_hardware<Earlier: SecretSlots + 'static>(
    earlier: Earlier,
    device_files: &DeviceFiles,
    hardware: Option<Arc<dyn SecureHardware>>,
) -> OpenedStore {
    let Some(hardware) = hardware else {
        return OpenedStore {
            secrets: Arc::new(earlier),
            key_protection: KeyProtection::WithoutHardware,
        };
    };
    let key_kind = hardware.key_kind();
    let sealed_store = HardwareSealedStore::new(
        hardware,
        device_files.hardware_key_path(),
        device_files.sealed_identity_path(),
    );
    OpenedStore {
        secrets: Arc::new(UpgradedStore::new(sealed_store.clone(), earlier)),
        key_protection: KeyProtection::SealedByHardware {
            key_kind,
            sealed_store,
        },
    }
}
