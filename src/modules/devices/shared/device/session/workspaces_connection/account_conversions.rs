use crate::devices::shared::{AccountView, Device, DeviceRole, can_run_tasks};
use crate::workspaces::{AccountWorkspaces, WorkspaceDevice};

#[must_use]
pub fn describe_account(account: AccountView) -> AccountWorkspaces {
    AccountWorkspaces {
        device: describe_device(&account.device),
        workspaces: account.workspaces,
        sealed_keys: account.sealed_workspace_keys,
        needing_new_key: account.workspaces_needing_new_key,
        key_revision: account.key_revision,
    }
}

#[must_use]
pub fn describe_device(device: &Device) -> WorkspaceDevice {
    WorkspaceDevice {
        id: device.id.clone(),
        sealing_public_key: device.sealing_public_key.clone(),
        is_client: device.role != DeviceRole::Runner,
        is_runner: can_run_tasks(device.role),
        is_revoked: device.revoked,
        workspaces: device.workspaces.clone(),
        workspace_proofs: device.workspace_proofs.clone(),
    }
}

#[must_use]
pub fn put_workspaces_into(
    device: Device,
    kept: AccountWorkspaces,
) -> AccountView {
    AccountView {
        device: Device {
            workspaces: kept.device.workspaces,
            workspace_proofs: kept.device.workspace_proofs,
            ..device
        },
        workspaces: kept.workspaces,
        sealed_workspace_keys: kept.sealed_keys,
        workspaces_needing_new_key: kept.needing_new_key,
        key_revision: kept.key_revision,
    }
}
