use orchestration_api::work::{RepositoryAccessRequest, RunAssignment};
use orchestration_core::identifiers::RunId;

use crate::runner_server::{RunnerServer, ServerError};

#[derive(Clone, Debug)]
pub(crate) struct RepositoryAccess {
    run_id: RunId,
    step_name: String,
    run_token: Option<String>,
}

impl RepositoryAccess {
    pub(crate) fn of_assignment(assignment: &RunAssignment) -> Self {
        Self {
            run_id: assignment.run.id,
            step_name: assignment.step_name.clone(),
            run_token: assignment.run_token.clone(),
        }
    }

    pub(crate) async fn require<S: RunnerServer>(
        &self,
        server: &S,
        repository_address: &str,
    ) -> Result<(), ServerError> {
        let Some(run_token) = &self.run_token else {
            return Ok(());
        };
        let request = RepositoryAccessRequest {
            step_name: self.step_name.clone(),
            run_token: run_token.clone(),
            repository_address: repository_address.to_owned(),
        };
        server.check_repository_access(self.run_id, &request).await
    }
}
