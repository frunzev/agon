#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

use serde::{Deserialize, Serialize};

use crate::workflows::shared::WorkflowSignature;

#[cfg(feature = "device")]
pub use device::{
    SIGN_WORKFLOW_COMMAND_NAMES, handle_sign_workflow_command,
    send_workflow_signature,
};
#[cfg(feature = "server")]
pub use server::answer_requests;

pub const WORKFLOW_SIGNATURE: &str = "/workflows/{workflow_id}/signature";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignWorkflowRequest {
    pub signature: WorkflowSignature,
}
