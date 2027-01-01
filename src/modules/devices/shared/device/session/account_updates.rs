use agon_shared::encryption::DeviceIdentity;
use tokio::sync::MutexGuard;

use super::device_session::DeviceSession;
use crate::devices::shared::{
    AccountView, KEY_NOT_CHANGED, Node, NodeError, TrustRecord,
    accept_account, describe_account, describe_device, log_link_failure,
};
use crate::workspaces::{answer_key_requests, catch_up_server};

impl Node {
    pub(crate) async fn lock_account_updates(&self) -> MutexGuard<'_, ()> {
        self.account_updates.lock().await
    }

    pub(crate) async fn refresh_saved_account(
        &self,
        session: &DeviceSession,
    ) -> Result<AccountView, NodeError> {
        let _account_update = self.lock_account_updates().await;
        let fresh_account = self.take_over_account(session).await?;
        answer_key_requests(self, &describe_account(fresh_account)).await;
        self.load_saved_account()
    }

    pub(crate) async fn take_over_account(
        &self,
        session: &DeviceSession,
    ) -> Result<AccountView, NodeError> {
        self.require_current_identity(session)?;
        self.prove_earlier_account(session).await?;
        let listed_devices = session.client().list_unproven_devices().await?;
        self.repeat_lost_revocations(session, &listed_devices)
            .await?;
        let own_id = session.identity.device_id();
        self.trusted_devices.learn(&own_id, listed_devices)?;
        self.leave_removed_servers()?;
        let saved_account = self.load_saved_account()?;
        let answered = session.client().read_account().await?;
        let keys_there = answered.sealed_workspace_keys.clone();
        let fresh_account = accept_account(
            &session.identity,
            &self.trusted_devices,
            &saved_account.sealed_workspace_keys,
            answered,
        )?;
        self.device_files.save_account(&fresh_account)?;
        let own_device = describe_device(&fresh_account.device);
        let catching_up = catch_up_server(self, &own_device, &keys_there);
        if let Err(problem) = catching_up.await {
            log_link_failure(KEY_NOT_CHANGED, &problem);
        }
        Ok(fresh_account)
    }

    pub(crate) fn load_saved_account(&self) -> Result<AccountView, NodeError> {
        self.device_files
            .load_account()?
            .ok_or(NodeError::NoAccount)
    }

    pub(crate) async fn begin_account(
        &self,
        identity: &DeviceIdentity,
        record: &TrustRecord,
        answered: AccountView,
    ) -> Result<AccountView, NodeError> {
        let _account_update = self.lock_account_updates().await;
        self.require_identity_in_use(identity)?;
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
        self.require_identity_in_use(&session.identity)
    }

    fn require_identity_in_use(
        &self,
        used_identity: &DeviceIdentity,
    ) -> Result<(), NodeError> {
        let current_identity = self.find_identity()?;
        let is_current = current_identity.is_some_and(|identity| {
            identity.public_identity() == used_identity.public_identity()
        });
        if !is_current {
            return Err(NodeError::NoAccount);
        }
        Ok(())
    }
}
