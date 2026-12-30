use serde::Serialize;

use crate::devices::shared::{AccountView, Device};
use crate::workspaces::Workspace;

#[derive(Debug, Serialize)]
pub struct AccountSummary {
    pub(crate) device: Device,
    pub(crate) workspaces: Vec<Workspace>,
}

pub fn summarize_account(account: &AccountView) -> AccountSummary {
    AccountSummary {
        device: account.device.clone(),
        workspaces: account.workspaces.clone(),
    }
}
