use zeroize::Zeroizing;

use super::IdentityStoreError;
use super::hardware_sealed_store::HardwareSealedStore;
use super::secret_slots::{SecretSlot, SecretSlots};

#[derive(Debug)]
pub struct UpgradedStore<Earlier> {
    sealed: HardwareSealedStore,
    earlier: Earlier,
}

impl<Earlier: SecretSlots> UpgradedStore<Earlier> {
    pub fn new(sealed: HardwareSealedStore, earlier: Earlier) -> Self {
        Self { sealed, earlier }
    }
}

impl<Earlier: SecretSlots> SecretSlots for UpgradedStore<Earlier> {
    fn read_slot(
        &self,
        slot: SecretSlot,
    ) -> Result<Option<Zeroizing<Vec<u8>>>, IdentityStoreError> {
        if let Some(secret_bytes) = self.sealed.read_slot(slot)? {
            return Ok(Some(secret_bytes));
        }
        self.earlier.read_slot(slot)
    }

    fn write_slot(
        &self,
        slot: SecretSlot,
        secret: &[u8],
    ) -> Result<(), IdentityStoreError> {
        self.sealed.write_slot(slot, secret)?;
        self.earlier.forget_slot(slot)
    }

    fn forget_slot(&self, slot: SecretSlot) -> Result<(), IdentityStoreError> {
        self.sealed.forget_slot(slot)?;
        self.earlier.forget_slot(slot)
    }
}
