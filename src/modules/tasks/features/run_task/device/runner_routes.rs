use agon_shared::ids::{DeviceId, RunId};
use reqwest::Method;

use crate::devices::{
    NodeError, SignedServerClient, decode_answer, fill_route,
};
use crate::tasks::shared::{
    ClaimRequest, ClaimResponse, ForgottenWork, HeartbeatRequest, RUN_EVENTS,
    RUN_REPOSITORY_ACCESS, RUNNER_ACCEPTING, RUNNER_CLAIM, RUNNER_HEARTBEAT,
    RUNNERS, RepositoryAccessRequest, RunEventsRequest, Runner,
    SetAcceptingRunsRequest, fill_run_route,
};

const DEVICE_PLACEHOLDER: &str = "device_id";

impl SignedServerClient<'_> {
    pub async fn list_runners(&self) -> Result<Vec<Runner>, NodeError> {
        self.fetch(RUNNERS).await
    }

    pub async fn send_heartbeat(
        &self,
        request: &HeartbeatRequest,
    ) -> Result<ForgottenWork, NodeError> {
        let answer = self
            .post_repeatable_when(true, RUNNER_HEARTBEAT, request)
            .await?;
        decode_answer(&answer)
    }

    pub async fn claim_run(
        &self,
        request: &ClaimRequest,
    ) -> Result<ClaimResponse, NodeError> {
        let answer = self
            .post_repeatable_when(true, RUNNER_CLAIM, request)
            .await?;
        decode_answer(&answer)
    }

    pub async fn check_repository_access(
        &self,
        run_id: RunId,
        request: &RepositoryAccessRequest,
    ) -> Result<(), NodeError> {
        let path = fill_run_route(RUN_REPOSITORY_ACCESS, run_id);
        self.post_repeatable_when(true, &path, request).await?;
        Ok(())
    }

    pub async fn send_run_events(
        &self,
        run_id: RunId,
        request: &RunEventsRequest,
    ) -> Result<(), NodeError> {
        let path = fill_run_route(RUN_EVENTS, run_id);
        let is_numbered = request.batch_id.is_some();
        self.post_repeatable_when(is_numbered, &path, request)
            .await?;
        Ok(())
    }

    pub async fn set_accepting_runs(
        &self,
        device_id: &DeviceId,
        request: &SetAcceptingRunsRequest,
    ) -> Result<(), NodeError> {
        let path = fill_route(
            RUNNER_ACCEPTING,
            &[(DEVICE_PLACEHOLDER, &device_id.0)],
        )?;
        self.submit(Method::PUT, &path, request).await
    }
}
