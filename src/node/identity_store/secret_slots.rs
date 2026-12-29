use orchestration_security::identity::DeviceIdentity;
use orchestration_security::peer_addresses::PeerSecret;
use zeroize::Zeroizing;

use super::{
    IdentityStore, IdentityStoreError, PEER_SECRET_LENGTH,
    read_stored_identity, read_stored_peer_secret,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretSlot {
    Identity,
    PeerSecret,
    AgentCredential,
}

pub trait SecretSlots: Send + Sync + std::fmt::Debug {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError>;

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError>;

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError>;
}

impl<Store: SecretSlots> IdentityStore for Store {
    fn load_identity(
        &self,
    ) -> Result<Option<DeviceIdentity>, IdentityStoreError> {
        let Some(secret_bytes) = self.read_slot(SecretSlot::Identity)? else {
            return Ok(None);
        };
        read_stored_identity(&secret_bytes).map(Some)
    }

    fn save_identity(
        &self,
        identity: &DeviceIdentity,
    ) -> Result<(), IdentityStoreError> {
        let secret = identity.secret_bytes();
        self.write_slot(SecretSlot::Identity, secret.as_slice())
    }

    fn load_peer_secret(
        &self,
    ) -> Result<Option<PeerSecret>, IdentityStoreError> {
        let Some(secret_bytes) = self.read_slot(SecretSlot::PeerSecret)?
        else {
            return Ok(None);
        };
        read_stored_peer_secret(&secret_bytes).map(Some)
    }

    fn save_peer_secret(
        &self,
        secret: &[u8; PEER_SECRET_LENGTH],
    ) -> Result<(), IdentityStoreError> {
        self.write_slot(SecretSlot::PeerSecret, secret)
    }

    fn forget_identity(&self) -> Result<(), IdentityStoreError> {
        self.forget_slot(SecretSlot::Identity)
    }

    fn forget_peer_secret(&self) -> Result<(), IdentityStoreError> {
        self.forget_slot(SecretSlot::PeerSecret)
    }

    fn load_agent_credential(
        &self,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        self.read_slot(SecretSlot::AgentCredential)
    }

    fn save_agent_credential(
        &self,
        encoded: &[u8],
    ) -> Result<(), IdentityStoreError> {
        self.write_slot(SecretSlot::AgentCredential, encoded)
    }

    fn forget_agent_credential(&self) -> Result<(), IdentityStoreError> {
        self.forget_slot(SecretSlot::AgentCredential)
    }
}
