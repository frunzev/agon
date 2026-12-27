use chrono::Utc;
use orchestration_api::accounts::ChangeDeviceRoleRequest;
use orchestration_api::catalog::AddWorkspaceDeviceRequest;
use orchestration_core::device::Device;
use orchestration_core::device_grant::DeviceGrant;
use orchestration_security::trust_record::TrustRecord;

use super::{DeviceSession, Node};
use crate::content_sealing::{KeyRecipient, hand_over_key};
use crate::device_trust::renew_founder_grant;
use crate::node_error::NodeError;

impl Node {
    pub(super) async fn prove_earlier_account(
        &self,
        session: &DeviceSession,
    ) -> Result<(), NodeError> {
        match self.trusted_devices.read() {
            Ok(_) => return Ok(()),
            Err(NodeError::NotLetIn) => {}
            Err(problem) => return Err(problem),
        }

        let saved_device = &session.account.device;
        let founder =
            renew_founder_grant(&session.identity, saved_device, Utc::now())?;
        let grant = founder.grant.clone().ok_or(NodeError::NotLetIn)?;
        let record = TrustRecord::begin_with(&founder)?;
        publish_grant(session, &founder, grant).await?;
        renew_own_workspace_keys(session, &founder).await?;
        self.trusted_devices.save(&record)
    }
}

async fn publish_grant(
    session: &DeviceSession,
    founder: &Device,
    grant: DeviceGrant,
) -> Result<(), NodeError> {
    let request = ChangeDeviceRoleRequest {
        role: founder.role,
        grant,
    };
    session
        .client()
        .change_device_role(&founder.id, &request)
        .await
}

async fn renew_own_workspace_keys(
    session: &DeviceSession,
    founder: &Device,
) -> Result<(), NodeError> {
    let client = session.client();
    let identity = &session.identity;
    let answered = client.read_account().await?;
    for workspace_id in answered.device.workspaces {
        let Ok(workspace_key) = session.keyring.key_for(workspace_id) else {
            continue;
        };
        let recipient = KeyRecipient::from(founder);
        let sealed_workspace_key =
            hand_over_key(identity, recipient, workspace_id, workspace_key)?;
        let request = AddWorkspaceDeviceRequest {
            device_id: founder.id.clone(),
            sealed_workspace_key,
        };
        client.add_workspace_device(workspace_id, &request).await?;
    }
    Ok(())
}
