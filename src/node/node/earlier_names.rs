use orchestration_api::earlier_names::{
    EarlierNames, PlainNames, SealEarlierNamesRequest, SealedNames,
};
use orchestration_core::device::DeviceRole;
use orchestration_security::sealing::{WorkspaceKey, seal_address, seal_name};

use super::{DeviceSession, Node};
use crate::link_logging::{NAMES_NOT_SEALED, log_link_failure};
use crate::node_error::NodeError;

impl Node {
    pub(crate) async fn seal_names_from_before(&self) {
        let sealing = self.ask_with_current_keys(|session| async move {
            seal_every_name(&session).await
        });
        if let Err(problem) = sealing.await {
            log_link_failure(NAMES_NOT_SEALED, &problem);
        }
    }
}

async fn seal_every_name(session: &DeviceSession) -> Result<(), NodeError> {
    if session.account.device.role == DeviceRole::Runner {
        return Ok(());
    }
    let client = session.client();
    let mut plain_names = client.list_earlier_names().await?;
    while plain_names != EarlierNames::default() {
        let sealed_names = seal_earlier_names(session, &plain_names)?;
        client.seal_earlier_names(&sealed_names).await?;
        let left_names = client.list_earlier_names().await?;
        if left_names == plain_names {
            break;
        }
        plain_names = left_names;
    }
    Ok(())
}

fn seal_earlier_names(
    session: &DeviceSession,
    plain_names: &EarlierNames,
) -> Result<SealEarlierNamesRequest, NodeError> {
    let mut sealed = SealEarlierNamesRequest {
        of_account: seal_names(
            session,
            &session.keyring.list_keys(),
            &plain_names.of_account,
        )?,
        ..SealEarlierNamesRequest::default()
    };
    for (workspace_id, names) in &plain_names.of_workspaces {
        let workspace_key = session.keyring.key_for(*workspace_id)?;
        let sealed_names = seal_names(session, &[workspace_key], names)?;
        sealed.of_workspaces.insert(*workspace_id, sealed_names);
    }
    Ok(sealed)
}

fn seal_names(
    session: &DeviceSession,
    workspace_keys: &[&WorkspaceKey],
    plain: &PlainNames,
) -> Result<SealedNames, NodeError> {
    let mut sealed = SealedNames::default();
    for name in &plain.names {
        let opened = session.keyring.open_names_within(name);
        let sealed_name = seal_name(workspace_keys, &opened)?;
        sealed.names.insert(name.clone(), sealed_name);
    }
    for address in &plain.addresses {
        let sealed_address = seal_address(workspace_keys, address)?;
        sealed.addresses.insert(address.clone(), sealed_address);
    }
    Ok(sealed)
}
