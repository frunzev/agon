use orchestration_api::accounts::AccountView;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::trust_record::TrustRecord;
use tokio::sync::MutexGuard;

use super::{DeviceSession, Node};
use crate::device_trust::accept_account;
use crate::node_error::NodeError;

impl Node {
    pub(crate) async fn lock_account_updates(&self) -> MutexGuard<'_, ()> {
        self.account_updates.lock().await
    }

    pub(crate) async fn refresh_saved_account(
        &self,
        session: &DeviceSession,
    ) -> Result<AccountView, NodeError> {
        let _account_update = self.lock_account_updates().await;
        self.require_current_identity(session)?;
        self.prove_earlier_account(session).await?;
        session.list_devices().await?;
        let saved_account = self
            .device_files
            .load_account()?
            .ok_or(NodeError::NoAccount)?;
        let fresh_account = accept_account(
            &session.identity,
            &self.trusted_devices,
            &saved_account.sealed_workspace_keys,
            session.client().read_account().await?,
        )?;
        self.device_files.save_account(&fresh_account)?;
        Ok(fresh_account)
    }

    pub(crate) async fn begin_account(
        &self,
        identity: &DeviceIdentity,
        record: &TrustRecord,
        answered: AccountView,
    ) -> Result<AccountView, NodeError> {
        let _account_update = self.lock_account_updates().await;
        self.trusted_devices.save(record)?;
        let account = accept_account(
            identity,
            &self.trusted_devices,
            &[],
            answered.clone(),
        )?;
        if account != answered {
            return Err(NodeError::UnexpectedAnswer(
                "a workspace key comes from no trusted device".to_owned(),
            ));
        }
        self.device_files.save_account(&account)?;
        Ok(account)
    }

    pub(super) fn require_current_identity(
        &self,
        session: &DeviceSession,
    ) -> Result<(), NodeError> {
        let session_identity = session.identity.public_identity();
        let current_identity = self.find_identity()?;
        let is_current = current_identity.is_some_and(|identity| {
            identity.public_identity() == session_identity
        });
        if !is_current {
            return Err(NodeError::NoAccount);
        }
        Ok(())
    }
}
