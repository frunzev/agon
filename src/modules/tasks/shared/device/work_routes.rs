use agon_shared::ids::{ApprovalId, RunId, TaskId, WorkspaceId};
use reqwest::Method;

use crate::devices::{
    NodeError, SignedServerClient, decode_answer, fill_identifier_route,
};
use crate::tasks::shared::{
    APPROVAL_DECISION, APPROVALS, ApprovalRequest,
    ChangeWorkspaceApprovalPolicyRequest, CreateApprovalRequest,
    DecideApprovalRequest, RUN, RUN_CANCEL, RUN_MESSAGES, RUN_RETRY, RUNS,
    Run, SaveTaskRequest, SendChatMessageRequest, TASK, TASK_RUNS, TASKS,
    Task, TaskSaved, UpdateTaskRequest, WORKSPACE_APPROVAL_POLICY,
};
use crate::workspaces::Workspace;

const TASK_PLACEHOLDER: &str = "task_id";
const RUN_PLACEHOLDER: &str = "run_id";
const APPROVAL_PLACEHOLDER: &str = "approval_id";
const WORKSPACE_PLACEHOLDER: &str = "workspace_id";

impl SignedServerClient<'_> {
    pub async fn list_tasks(&self) -> Result<Vec<Task>, NodeError> {
        self.fetch(TASKS).await
    }

    pub async fn save_task(
        &self,
        request: &SaveTaskRequest,
    ) -> Result<TaskSaved, NodeError> {
        self.exchange(Method::POST, TASKS, request).await
    }

    pub async fn update_task(
        &self,
        task_id: TaskId,
        request: &UpdateTaskRequest,
    ) -> Result<Task, NodeError> {
        let path = fill_task_route(TASK, task_id);
        self.exchange(Method::PUT, &path, request).await
    }

    pub async fn delete_task(&self, task_id: TaskId) -> Result<(), NodeError> {
        let path = fill_task_route(TASK, task_id);
        self.submit_without_body(Method::DELETE, &path).await?;
        Ok(())
    }

    pub async fn start_task(&self, task_id: TaskId) -> Result<Run, NodeError> {
        let path = fill_task_route(TASK_RUNS, task_id);
        let answer = self.submit_without_body(Method::POST, &path).await?;
        decode_answer(&answer)
    }

    pub async fn list_task_runs(
        &self,
        task_id: TaskId,
    ) -> Result<Vec<Run>, NodeError> {
        let path = fill_task_route(TASK_RUNS, task_id);
        self.fetch(&path).await
    }

    pub async fn list_runs(&self) -> Result<Vec<Run>, NodeError> {
        self.fetch(RUNS).await
    }

    pub async fn read_run(&self, run_id: RunId) -> Result<Run, NodeError> {
        let path = fill_run_route(RUN, run_id);
        self.fetch(&path).await
    }

    pub async fn cancel_run(&self, run_id: RunId) -> Result<(), NodeError> {
        let path = fill_run_route(RUN_CANCEL, run_id);
        self.submit_without_body(Method::POST, &path).await?;
        Ok(())
    }

    pub async fn retry_run(&self, run_id: RunId) -> Result<(), NodeError> {
        let path = fill_run_route(RUN_RETRY, run_id);
        self.submit_without_body(Method::POST, &path).await?;
        Ok(())
    }

    pub async fn send_chat_message(
        &self,
        run_id: RunId,
        request: &SendChatMessageRequest,
    ) -> Result<(), NodeError> {
        let path = fill_run_route(RUN_MESSAGES, run_id);
        self.submit(Method::POST, &path, request).await
    }

    pub async fn list_approvals(
        &self,
    ) -> Result<Vec<ApprovalRequest>, NodeError> {
        self.fetch(APPROVALS).await
    }

    pub async fn create_approval(
        &self,
        request: &CreateApprovalRequest,
    ) -> Result<ApprovalRequest, NodeError> {
        let is_numbered = request.id.is_some();
        let answer = self
            .post_repeatable_when(is_numbered, APPROVALS, request)
            .await?;
        decode_answer(&answer)
    }

    pub async fn decide_approval(
        &self,
        approval_id: ApprovalId,
        request: &DecideApprovalRequest,
    ) -> Result<(), NodeError> {
        let path = fill_identifier_route(
            APPROVAL_DECISION,
            APPROVAL_PLACEHOLDER,
            approval_id.0,
        );
        self.submit(Method::POST, &path, request).await
    }

    pub async fn change_workspace_approval_policy(
        &self,
        workspace_id: WorkspaceId,
        request: &ChangeWorkspaceApprovalPolicyRequest,
    ) -> Result<Workspace, NodeError> {
        let path = fill_identifier_route(
            WORKSPACE_APPROVAL_POLICY,
            WORKSPACE_PLACEHOLDER,
            workspace_id.0,
        );
        self.exchange(Method::PUT, &path, request).await
    }
}

pub fn fill_run_route(template: &str, run_id: RunId) -> String {
    fill_identifier_route(template, RUN_PLACEHOLDER, run_id.0)
}

fn fill_task_route(template: &str, task_id: TaskId) -> String {
    fill_identifier_route(template, TASK_PLACEHOLDER, task_id.0)
}
