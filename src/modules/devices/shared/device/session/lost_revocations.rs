use super::device_session::DeviceSession;
use crate::devices::shared::{
    Device, Node, NodeError, REVOCATION_NOT_REPEATED, approve_revocation,
    log_link_failure,
};

impl Node {
    pub(super) async fn repeat_lost_revocations(
        &self,
        session: &DeviceSession,
        listed: &[Device],
    ) -> Result<(), NodeError> {
        let record = self.trusted_devices.read()?;
        for device_id in record.find_lost_revocations(listed) {
            let kept_devices = record.list_kept_devices(&device_id);
            let request = approve_revocation(
                &session.identity,
                &device_id,
                kept_devices,
            );
            let repeated =
                session.client().revoke_device(&device_id, &request).await;
            if let Err(problem) = repeated {
                log_link_failure(REVOCATION_NOT_REPEATED, &problem);
            }
        }
        Ok(())
    }
}
