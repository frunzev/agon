use agon_modules::workspaces::{
    AccountUpdates, AccountWorkspaces, DeviceProblem, KeySafe,
};

use super::account_conversions::{describe_account, put_workspaces_into};
use crate::link_logging::{KEY_NOT_CHANGED, log_link_failure};
use crate::node::{DeviceSession, Node};

impl AccountUpdates for Node {
    type Session = DeviceSession;

    fn open_session(&self) -> Result<DeviceSession, DeviceProblem> {
        Ok(Self::open_session(self)?)
    }

    fn pause_updates(&self) -> impl Future<Output = impl Send> + Send {
        self.lock_account_updates()
    }

    async fn take_over_account(
        &self,
        session: &DeviceSession,
    ) -> Result<AccountWorkspaces, DeviceProblem> {
        let account = Self::take_over_account(self, session).await?;
        Ok(describe_account(account))
    }

    async fn refresh_account(
        &self,
        session: &DeviceSession,
    ) -> Result<AccountWorkspaces, DeviceProblem> {
        let account = self.refresh_saved_account(session).await?;
        Ok(describe_account(account))
    }

    fn report_unchanged_key(&self, problem: &DeviceProblem) {
        log_link_failure(KEY_NOT_CHANGED, problem);
    }
}

impl KeySafe for Node {
    fn load_workspaces(&self) -> Result<AccountWorkspaces, DeviceProblem> {
        Ok(describe_account(self.load_saved_account()?))
    }

    fn save_workspaces(
        &self,
        workspaces: &AccountWorkspaces,
    ) -> Result<(), DeviceProblem> {
        let saved = self.load_saved_account()?;
        let account = put_workspaces_into(saved.device, workspaces.clone());
        Ok(self.device_files().save_account(&account)?)
    }
}
