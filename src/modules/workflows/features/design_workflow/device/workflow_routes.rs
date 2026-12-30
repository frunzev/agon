use agon_shared::ids::WorkflowId;
use reqwest::Method;

use crate::devices::{NodeError, SignedServerClient};
use crate::workflows::features::design_workflow::{
    SaveWorkflowRequest, WORKFLOW, WORKFLOW_DISCARD,
};
use crate::workflows::shared::{WORKFLOWS, fill_workflow_route};

impl SignedServerClient<'_> {
    pub async fn create_workflow(
        &self,
        request: &SaveWorkflowRequest,
    ) -> Result<(), NodeError> {
        self.submit(Method::POST, WORKFLOWS, request).await
    }

    pub async fn update_workflow(
        &self,
        workflow_id: WorkflowId,
        request: &SaveWorkflowRequest,
    ) -> Result<(), NodeError> {
        let path = fill_workflow_route(WORKFLOW, workflow_id);
        self.submit(Method::PUT, &path, request).await
    }

    pub async fn delete_workflow(
        &self,
        workflow_id: WorkflowId,
    ) -> Result<(), NodeError> {
        let path = fill_workflow_route(WORKFLOW, workflow_id);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }

    pub async fn discard_workflow_change(
        &self,
        workflow_id: WorkflowId,
    ) -> Result<(), NodeError> {
        let path = fill_workflow_route(WORKFLOW_DISCARD, workflow_id);
        self.submit_without_body(Method::POST, &path).await?;
        Ok(())
    }
}
