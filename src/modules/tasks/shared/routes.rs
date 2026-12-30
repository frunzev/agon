pub const WORKSPACE_APPROVAL_POLICY: &str =
    "/workspaces/{workspace_id}/approval-policy";
pub const WORKSPACE_ATTACHED_FILE: &str =
    "/workspaces/{workspace_id}/attached-files/{file_id}";
pub const TASKS: &str = "/tasks";
pub const TASK: &str = "/tasks/{task_id}";
pub const TASK_RUNS: &str = "/tasks/{task_id}/runs";
pub const RUNS: &str = "/runs";
pub const RUN: &str = "/runs/{run_id}";
pub const RUN_CANCEL: &str = "/runs/{run_id}/cancel";
pub const RUN_RETRY: &str = "/runs/{run_id}/retry";
pub const RUN_MESSAGES: &str = "/runs/{run_id}/messages";
pub const RUN_EVENTS: &str = "/runs/{run_id}/events";
pub const RUN_REPOSITORY_ACCESS: &str = "/runs/{run_id}/repository-access";
pub const RUN_STEP_ANSWER: &str = "/runs/{run_id}/steps/{step_name}/answer";
pub const PERSON_STEPS: &str = "/person-steps";
pub const RUNNERS: &str = "/runners";
pub const RUNNER_HEARTBEAT: &str = "/runners/heartbeat";
pub const RUNNER_CLAIM: &str = "/runners/claim";
pub const RUNNER_ACCEPTING: &str = "/runners/{device_id}/accepting";
pub const APPROVALS: &str = "/approvals";
pub const APPROVAL_DECISION: &str = "/approvals/{approval_id}/decision";
