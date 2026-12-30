use chrono::Utc;

use super::device_session::DeviceSession;
use crate::devices::shared::{
    ChangeDeviceRoleRequest, Device, DeviceGrant, Node, NodeError,
    TrustRecord, renew_founder_grant,
};
use crate::workspaces::renew_own_workspace_keys;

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
        let answered = session.client().read_account().await?;
        let workspace_ids = answered.device.workspaces;
        renew_own_workspace_keys(session, &workspace_ids).await?;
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
