mod features;
mod shared;

#[cfg(feature = "server")]
use crate::devices::SharedServer;
#[cfg(feature = "server")]
use crate::workspaces::require_read_keys;
#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "server")]
pub use crate::workflows::features::design_workflow::{
    ChangeStamp, read_stored_signature_state,
    remove_workflows_seen_in_no_workspace, signed_workflow,
};
pub use crate::workflows::features::design_workflow::{
    SaveWorkflowRequest, WORKFLOW, WORKFLOW_DISCARD, lay_out_workflow,
};
#[cfg(feature = "device")]
pub use crate::workflows::features::design_workflow::{
    WORKFLOW_COMMAND_NAMES, handle_workflow_command,
    remove_skill_from_workflows, reseal_workflow, seal_workflow,
    seals_same_text,
};
#[cfg(feature = "device")]
pub use crate::workflows::features::sign_workflow::{
    SIGN_WORKFLOW_COMMAND_NAMES, handle_sign_workflow_command,
    send_workflow_signature,
};
pub use crate::workflows::features::sign_workflow::{
    SignWorkflowRequest, WORKFLOW_SIGNATURE,
};
pub use crate::workflows::shared::{
    AgentConnection, CanvasPosition, MAXIMUM_CONDITION_LENGTH,
    QUESTION_LINE_START, ROUND_LIMITS, SignatureState, StepKind, StepLimits,
    TASK_LINE_START, WORKFLOWS, Workflow, WorkflowAgent, WorkflowDocument,
    WorkflowListing, WorkflowProblem, WorkflowSignature, agents_in_order,
    describe_time_limit, find_agent_by_id, forward_connections,
    forward_reachable_agents, is_hidden_character, list_step_choices,
    loops_rerunning_agent, match_choice, read_document_state,
    render_workflow_document, render_yaml_scalar, sign_document,
    sign_workflow, signature_state, upstream_agents, validate_workflow,
};
#[cfg(feature = "device")]
pub use crate::workflows::shared::{open_sealed_document, open_workflow};

#[cfg(feature = "server")]
pub fn answer_requests(server: &SharedServer) -> Router<SharedServer> {
    let requests = features::design_workflow::answer_requests()
        .merge(features::sign_workflow::answer_requests());
    require_read_keys(server, requests)
}
