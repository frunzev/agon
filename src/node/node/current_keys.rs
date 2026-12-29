use agon_modules::workspaces::{DeviceProblem, ask_with_current_keys};

use super::{DeviceSession, Node};
use crate::node_error::NodeError;

impl Node {
    pub(crate) async fn ask_with_current_keys<Answer, Asking>(
        &self,
        ask: impl Fn(DeviceSession) -> Asking,
    ) -> Result<Answer, NodeError>
    where
        Asking: Future<Output = Result<Answer, NodeError>>,
    {
        let ask = |session: DeviceSession| {
            let asking = ask(session);
            async move { asking.await.map_err(DeviceProblem::from) }
        };
        Ok(ask_with_current_keys(self, ask).await?)
    }

    pub(crate) async fn renew_account(&self) -> Result<(), NodeError> {
        let session = self.open_session()?;
        self.refresh_saved_account(&session).await?;
        Ok(())
    }
}
