use std::collections::{BTreeMap, BTreeSet, VecDeque};

use agon_modules::workspaces::{
    AccountWorkspaces, ServerRequest, TrustedSenders, WorkspaceDevice,
};
use agon_shared::ids::{DeviceId, WorkspaceId};

#[derive(Clone, Debug)]
pub struct ListedDevice {
    pub view: WorkspaceDevice,
    pub is_let_in: bool,
    pub is_removed_here: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Trust {
    pub clients: BTreeSet<DeviceId>,
    pub newest: BTreeMap<WorkspaceId, u64>,
}

impl TrustedSenders for Trust {
    fn is_trusted_client(&self, device_id: &DeviceId) -> bool {
        self.clients.contains(device_id)
    }

    fn is_outdated_key(
        &self,
        workspace: WorkspaceId,
        generation: u64,
    ) -> bool {
        let newest = self.newest.get(&workspace);
        newest.is_some_and(|newest| generation < *newest)
    }
}

#[derive(Debug)]
pub struct Records {
    pub saved: AccountWorkspaces,
    pub listed: Vec<ListedDevice>,
    pub trust: Trust,
    pub refusals: VecDeque<u16>,
    pub requests: Vec<ServerRequest>,
    pub reports: Vec<String>,
    pub project_workspaces: Vec<WorkspaceId>,
    pub takeovers: usize,
    pub refreshes: usize,
    pub is_asked_after_takeover: bool,
    pub hides_new_workspaces: bool,
}
