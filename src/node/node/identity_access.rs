use std::sync::{Arc, MutexGuard, PoisonError};

use orchestration_core::device::HardwareKeyKind;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::{
    PeerSecret, generate_peer_secret,
};

use super::{CachedIdentity, Node};
use crate::identity_store::{IdentityStore, KeyProtection};
use crate::node_error::NodeError;

impl Node {
    pub fn forget_identity(&self) -> Result<(), NodeError> {
        let mut cached_identity = self.lock_identity();
        self.identity_store
            .forget_identity()
            .map_err(NodeError::IdentityNotForgotten)?;
        *cached_identity = None;
        Ok(())
    }

    pub fn find_identity(&self) -> Result<CachedIdentity, NodeError> {
        let mut cached_identity = self.lock_identity();
        self.load_into_cache(&mut cached_identity)
    }

    pub fn find_or_create_identity(
        &self,
    ) -> Result<Arc<DeviceIdentity>, NodeError> {
        let mut cached_identity = self.lock_identity();
        if let Some(identity) = self.load_into_cache(&mut cached_identity)? {
            return Ok(identity);
        }
        let identity = DeviceIdentity::generate()?;
        self.identity_store.save_identity(&identity)?;
        let shared_identity = Arc::new(identity);
        *cached_identity = Some(Arc::clone(&shared_identity));
        Ok(shared_identity)
    }

    pub(crate) fn refuse_plain_file_key(&self) -> Result<(), NodeError> {
        match &self.key_protection {
            KeyProtection::HardwareLeftUnused => {
                Err(NodeError::PlainFileKeyRefused)
            }
            KeyProtection::SealedByHardware { .. }
            | KeyProtection::WithoutHardware => Ok(()),
        }
    }

    pub(crate) fn prepare_pairing_identity(
        &self,
    ) -> Result<Arc<DeviceIdentity>, NodeError> {
        if let KeyProtection::SealedByHardware { sealed_store, .. } =
            &self.key_protection
            && sealed_store.load_identity()?.is_none()
        {
            self.forget_identity()?;
        }
        self.find_or_create_identity()
    }

    pub(crate) fn key_kind(&self) -> HardwareKeyKind {
        self.key_protection.key_kind()
    }

    pub fn find_or_create_peer_secret(&self) -> Result<PeerSecret, NodeError> {
        if let Some(peer_secret) = self.identity_store.load_peer_secret()? {
            return Ok(peer_secret);
        }
        let peer_secret = generate_peer_secret()?;
        self.identity_store.save_peer_secret(&peer_secret)?;
        Ok(peer_secret)
    }

    fn load_into_cache(
        &self,
        cached_identity: &mut CachedIdentity,
    ) -> Result<CachedIdentity, NodeError> {
        if cached_identity.is_none() {
            let stored_identity = self.identity_store.load_identity()?;
            *cached_identity = stored_identity.map(Arc::new);
        }
        Ok(cached_identity.clone())
    }

    fn lock_identity(&self) -> MutexGuard<'_, CachedIdentity> {
        self.cached_identity
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
