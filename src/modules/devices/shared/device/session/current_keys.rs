use super::device_session::DeviceSession;
use crate::devices::shared::{Node, NodeError};
use crate::workspaces::{DeviceProblem, ask_with_current_keys};

impl Node {
    pub(crate) async fn ask_with_current_keys<Answer, Asking>(
        &self,
        ask: impl Fn(DeviceSession) -> Asking,
    ) -> Result<Answer, NodeError>
    where
        Asking: Future<Output = Result<Answer, NodeError>>,
    {
        self.settle_server_group().await;
        let ask = |session: DeviceSession| {
            let asking = ask(session);
            async move { asking.await.map_err(DeviceProblem::from) }
        };
        Ok(ask_with_current_keys(self, ask).await?)
    }

    pub async fn renew_account(&self) -> Result<(), NodeError> {
        self.settle_server_group().await;
        let session = self.open_session()?;
        self.refresh_saved_account(&session).await?;
        Ok(())
    }
}
