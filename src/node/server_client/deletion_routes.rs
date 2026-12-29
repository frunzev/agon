use agon_modules::workspaces::WORKSPACE;
use agon_shared::ids::{ProjectId, TaskId, WorkflowId, WorkspaceId};
use orchestration_api::routes::{PROJECT, TASK, WORKFLOW};
use reqwest::Method;
use uuid::Uuid;

use super::route_paths::fill_identifier_route;
use super::signed_server_client::SignedServerClient;
use crate::node_error::NodeError;

const PROJECT_PLACEHOLDER: &str = "project_id";
const WORKFLOW_PLACEHOLDER: &str = "workflow_id";
const TASK_PLACEHOLDER: &str = "task_id";
const WORKSPACE_PLACEHOLDER: &str = "workspace_id";

impl SignedServerClient<'_> {
    pub async fn delete_project(
        &self,
        project_id: ProjectId,
    ) -> Result<(), NodeError> {
        self.delete_record(PROJECT, PROJECT_PLACEHOLDER, project_id.0)
            .await
    }

    pub async fn delete_workflow(
        &self,
        workflow_id: WorkflowId,
    ) -> Result<(), NodeError> {
        self.delete_record(WORKFLOW, WORKFLOW_PLACEHOLDER, workflow_id.0)
            .await
    }

    pub async fn delete_task(&self, task_id: TaskId) -> Result<(), NodeError> {
        self.delete_record(TASK, TASK_PLACEHOLDER, task_id.0).await
    }

    pub async fn delete_workspace(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<(), NodeError> {
        self.delete_record(WORKSPACE, WORKSPACE_PLACEHOLDER, workspace_id.0)
            .await
    }

    async fn delete_record(
        &self,
        template: &str,
        placeholder: &str,
        identifier: Uuid,
    ) -> Result<(), NodeError> {
        let path = fill_identifier_route(template, placeholder, identifier);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }
}
