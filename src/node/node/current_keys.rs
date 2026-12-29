use reqwest::StatusCode;

use super::{DeviceSession, Node};
use crate::content_sealing::WorkspaceKeyProblem;
use crate::node_error::NodeError;

impl Node {
    pub(crate) async fn ask_with_current_keys<Answer, Asking>(
        &self,
        ask: impl Fn(DeviceSession) -> Asking,
    ) -> Result<Answer, NodeError>
    where
        Asking: Future<Output = Result<Answer, NodeError>>,
    {
        match ask(self.open_session()?).await {
            Err(problem) if needs_current_keys(&problem) => {
                self.renew_account().await?;
                ask(self.open_session()?).await
            }
            outcome => outcome,
        }
    }

    pub(crate) async fn renew_account(&self) -> Result<(), NodeError> {
        let session = self.open_session()?;
        self.refresh_saved_account(&session).await?;
        Ok(())
    }
}

pub(crate) fn needs_current_keys(problem: &NodeError) -> bool {
    let is_outdated = matches!(
        problem,
        NodeError::WorkspaceKey(WorkspaceKeyProblem::Outdated)
    );
    is_outdated || problem.is_rejected_with(StatusCode::PRECONDITION_REQUIRED)
}
