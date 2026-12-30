use agon_shared::ids::WorkflowId;

use crate::devices::{NodeError, SignedServerClient, fill_identifier_route};
use crate::workflows::shared::{WORKFLOWS, WorkflowListing};

const WORKFLOW_PLACEHOLDER: &str = "workflow_id";

impl SignedServerClient<'_> {
    pub async fn list_workflows(
        &self,
    ) -> Result<Vec<WorkflowListing>, NodeError> {
        self.fetch(WORKFLOWS).await
    }
}

pub fn fill_workflow_route(template: &str, workflow_id: WorkflowId) -> String {
    fill_identifier_route(template, WORKFLOW_PLACEHOLDER, workflow_id.0)
}
