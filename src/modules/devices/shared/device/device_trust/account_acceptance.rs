use agon_shared::encryption::DeviceIdentity;

use super::own_removal::ignore_own_removal;
use super::trusted_devices::TrustedDevices;
use crate::devices::shared::{
    AccountView, Device, NodeError, describe_account, put_workspaces_into,
};
use crate::workspaces::{
    SealedWorkspaceKey, accept_workspaces_of_proven_device,
};

pub fn accept_account(
    identity: &DeviceIdentity,
    trusted_devices: &TrustedDevices,
    known_keys: &[SealedWorkspaceKey],
    mut account: AccountView,
) -> Result<AccountView, NodeError> {
    require_own_device(identity, &account.device)?;
    let own_device =
        ignore_own_removal(&identity.device_id(), vec![account.device]);
    account.device = trusted_devices
        .keep_proven(own_device)?
        .pop()
        .ok_or(NodeError::NotLetIn)?;
    let own_device = account.device.clone();
    let accepted = accept_workspaces_of_proven_device(
        trusted_devices,
        identity,
        known_keys,
        describe_account(account),
    )?;
    Ok(put_workspaces_into(own_device, accepted))
}

fn require_own_device(
    identity: &DeviceIdentity,
    device: &Device,
) -> Result<(), NodeError> {
    let own = identity.public_identity();
    let is_own_device = device.signing_public_key == own.signing_public_key
        && device.sealing_public_key == own.sealing_public_key;
    if is_own_device {
        return Ok(());
    }
    Err(NodeError::UnexpectedAnswer(
        "the account belongs to another device".to_owned(),
    ))
}
