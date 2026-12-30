mod device;
#[cfg(feature = "server")]
mod server;

use serde::{Deserialize, Serialize};

use crate::workflows::shared::Workflow;

pub use device::lay_out_workflow;
#[cfg(feature = "device")]
pub use device::{
    WORKFLOW_COMMAND_NAMES, handle_workflow_command,
    remove_skill_from_workflows, reseal_workflow, seal_workflow,
    seals_same_text,
};
#[cfg(feature = "server")]
pub use server::{
    ChangeStamp, answer_requests,
    read_signature_state as read_stored_signature_state,
    remove_workflows_seen_in_no_workspace, signed_workflow,
};

pub const WORKFLOW: &str = "/workflows/{workflow_id}";
pub const WORKFLOW_DISCARD: &str = "/workflows/{workflow_id}/discard";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SaveWorkflowRequest {
    pub workflow: Workflow,
}
