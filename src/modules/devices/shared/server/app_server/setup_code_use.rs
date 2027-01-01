use std::path::PathBuf;
use std::sync::MutexGuard;

use agon_shared::answering::ServerError;

use super::Server;
use crate::devices::SetupCode;
use crate::devices::shared::server::account_setup::SetupCodeClaim;

const POISONED_SETUP_CODE: &str = "the setup code lock is poisoned";

impl Server {
    #[must_use]
    pub fn setup_code_path(&self) -> PathBuf {
        self.storage.setup_code_path()
    }

    pub fn claim_setup_code(
        &self,
        offered_text: &str,
    ) -> Result<SetupCodeClaim<'_>, ServerError> {
        let setup_code = self.lock_setup_code()?;
        SetupCodeClaim::verify(setup_code, &self.storage, offered_text)
    }

    pub fn read_setup_code(&self) -> Result<Option<String>, ServerError> {
        Ok(self.lock_setup_code()?.as_ref().map(SetupCode::display))
    }

    fn lock_setup_code(
        &self,
    ) -> Result<MutexGuard<'_, Option<SetupCode>>, ServerError> {
        self.setup_code
            .lock()
            .map_err(|_| ServerError::Internal(POISONED_SETUP_CODE))
    }
}
