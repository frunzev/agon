use std::time::Duration;

use agon_shared::ids::DeviceId;
use reqwest::Method;
use tokio::time::{sleep, timeout};

#[cfg(feature = "server")]
use crate::devices::features::keep_backup::{
    ReturnWorkAnswer, ReturnWorkRequest,
};
#[cfg(feature = "server")]
use crate::devices::shared::SERVER_GROUP_RETURNED_WORK;
use crate::devices::shared::{
    JoinServerGroupRequest, NodeError, OutgoingRequest, SERVER_GROUP,
    SERVER_GROUP_BACKUP, SERVER_GROUP_MEMBER, SERVER_GROUP_MEMBERS,
    SERVER_GROUP_REPLICA, ServerGroupView, SignedServerClient, decode_answer,
    fill_route,
};

pub(crate) const PROBE_LIMIT: Duration = Duration::from_secs(3);
const PROBE_RETRY_PAUSE: Duration = Duration::from_millis(200);
const LATE_PROBE: &str = "the app server did not answer the probe in time";
const REPLICA_AFTER_PARAMETER: &str = "after";

impl SignedServerClient<'_> {
    pub async fn read_server_group(
        &self,
    ) -> Result<ServerGroupView, NodeError> {
        self.fetch(SERVER_GROUP).await
    }

    pub(crate) async fn probe_server_group(
        &self,
    ) -> Result<ServerGroupView, NodeError> {
        let asking = async {
            loop {
                let answer = self.read_server_group().await;
                if !matches!(answer, Err(NodeError::ServerUnreachable(_))) {
                    return answer;
                }
                sleep(PROBE_RETRY_PAUSE).await;
            }
        };
        timeout(PROBE_LIMIT, asking).await.unwrap_or_else(|_| {
            Err(NodeError::ServerUnreachable(LATE_PROBE.to_owned()))
        })
    }

    pub async fn join_server_group(
        &self,
        request: &JoinServerGroupRequest,
    ) -> Result<ServerGroupView, NodeError> {
        self.exchange(Method::PUT, SERVER_GROUP_MEMBERS, request)
            .await
    }

    pub async fn leave_server_group(
        &self,
        device_id: &DeviceId,
    ) -> Result<ServerGroupView, NodeError> {
        let path =
            fill_route(SERVER_GROUP_MEMBER, &[("device_id", &device_id.0)])?;
        let answer = self.submit_without_body(Method::DELETE, &path).await?;
        decode_answer(&answer)
    }

    pub async fn request_server_backup(
        &self,
        device_id: &DeviceId,
    ) -> Result<ServerGroupView, NodeError> {
        self.change_server_backup(Method::PUT, device_id).await
    }

    pub async fn withdraw_server_backup(
        &self,
        device_id: &DeviceId,
    ) -> Result<ServerGroupView, NodeError> {
        self.change_server_backup(Method::DELETE, device_id).await
    }

    #[cfg(feature = "server")]
    pub async fn return_work(
        &self,
        request: &ReturnWorkRequest,
    ) -> Result<ReturnWorkAnswer, NodeError> {
        self.exchange(Method::POST, SERVER_GROUP_RETURNED_WORK, request)
            .await
    }

    async fn change_server_backup(
        &self,
        method: Method,
        device_id: &DeviceId,
    ) -> Result<ServerGroupView, NodeError> {
        let path =
            fill_route(SERVER_GROUP_BACKUP, &[("device_id", &device_id.0)])?;
        let answer = self.submit_without_body(method, &path).await?;
        decode_answer(&answer)
    }

    pub async fn fetch_replica(
        &self,
        after_revision: u64,
        longest_wait: Duration,
    ) -> Result<Option<Vec<u8>>, NodeError> {
        let path = format!(
            "{SERVER_GROUP_REPLICA}?{REPLICA_AFTER_PARAMETER}={after_revision}"
        );
        let request = OutgoingRequest::without_body(Method::GET, &path)
            .waiting_up_to(longest_wait);
        let replica_bytes = self.send_request(request).await?;
        if replica_bytes.is_empty() {
            return Ok(None);
        }
        Ok(Some(replica_bytes))
    }
}
